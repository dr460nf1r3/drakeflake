//! The hive on the deployer VM and what the app's hub does around `drakeflake_fleet` there.

use core::time::Duration;
use std::collections::BTreeMap;
use std::path::PathBuf;

use drakeflake_exec::{Captured, Context, Invocation, LONG_TIMEOUT};
use drakeflake_fleet::{
    COLMENA_ENV, Colmena, DeployOptions, Goal, NodeName, NodeOptions, Progress, Reach, RollbackEnd,
    RollbackRecord, RollbackRecords, StatusRequest, apply_runs, rollback_args, rollback_end,
    ssh_config,
};

pub const TIMEOUT: Duration = Duration::from_secs(20);
const MAX_OUTPUT: usize = 16 * 1024 * 1024;
const RECORDS: &str = "rollback.json";

pub struct Deployer {
    pub hive: PathBuf,
    pub colmena: Colmena,
    pub context: Context,
    pub ssh_config: PathBuf,
    pub state: PathBuf,
}

pub struct Applied {
    pub succeeded: bool,
    pub output: String,
    /// As it was after the last line, before the exit code settles the nodes.
    pub progress: Progress,
    pub steps: Vec<(String, &'static str)>,
}

impl Applied {
    pub fn steps_of(&self, node: &str) -> Vec<&'static str> {
        self.steps
            .iter()
            .filter(|(name, _)| name == node)
            .map(|(_, step)| *step)
            .collect()
    }
}

impl Deployer {
    /// Refuses to run outside the VM, since the steps switch the systems of a hive.
    pub fn new() -> Self {
        assert_eq!(
            std::env::var("DRAKEFLAKE_VM_GUEST").as_deref(),
            Ok("1"),
            "this test deploys, so it runs only inside nix/vm-fleet-test.nix"
        );

        let state = path_from("DRAKEFLAKE_TEST_HIVE_STATE");
        let config = state.join("ssh_config");
        std::fs::write(&config, ssh_config(TIMEOUT, None)).unwrap();

        Self {
            hive: path_from("DRAKEFLAKE_TEST_HIVE"),
            colmena: Colmena::new(path_from(COLMENA_ENV)),
            context: Context::system(),
            ssh_config: config,
            state,
        }
    }

    pub fn save(&self, file: &str, text: &str) {
        std::fs::write(self.state.join(file), text).unwrap();
    }

    pub fn load(&self, file: &str) -> String {
        std::fs::read_to_string(self.state.join(file)).unwrap()
    }

    pub fn save_record(&self, node: &str, record: RollbackRecord) {
        let mut records = RollbackRecords::default();
        records.insert(&self.flake(), &name(node), record);
        self.save(RECORDS, &records.to_json().unwrap());
    }

    pub fn load_record(&self, node: &str) -> RollbackRecord {
        RollbackRecords::from_json(&self.load(RECORDS))
            .unwrap()
            .get(&self.flake(), node)
            .cloned()
            .expect("the deploy step left a record")
    }

    pub fn status(&self, nodes: &[&str]) -> BTreeMap<String, Reach> {
        let nodes: Vec<NodeName> = nodes.iter().map(|node| name(node)).collect();

        self.colmena
            .status(
                &self.context,
                &StatusRequest {
                    flake_dir: &self.hive,
                    nodes: &nodes,
                    timeout: TIMEOUT,
                    ssh_config: Some(&self.ssh_config),
                },
            )
            .unwrap()
    }

    /// One `colmena apply` with the default options and `goal`.
    pub fn apply(&self, nodes: &[&str], goal: Goal) -> Applied {
        let options = DeployOptions {
            goal,
            ..DeployOptions::default()
        };

        let placed: Vec<(NodeName, NodeOptions)> = nodes
            .iter()
            .map(|node| (name(node), NodeOptions::from(&options)))
            .collect();

        let runs = apply_runs(&placed, &options).unwrap();
        let [run] = runs.as_slice() else {
            panic!("nodes with equal options share one run: {runs:?}");
        };

        let captured = self.run(&run.args);
        let output = captured.stderr().to_owned();
        let mut progress = Progress::new(&run.nodes).with_goal(goal);
        let mut steps = Vec::new();

        for line in output.lines() {
            let before = progress.nodes().clone();

            if progress.observe(line) {
                steps.extend(
                    progress
                        .nodes()
                        .iter()
                        .filter(|(node, state)| before.get(*node) != Some(*state))
                        .map(|(node, state)| (node.clone(), state.word())),
                );
            }
        }

        Applied {
            succeeded: captured.success(),
            output,
            progress,
            steps,
        }
    }

    pub fn roll_back(&self, node: &str, record: &RollbackRecord) -> RollbackEnd {
        let captured = self.run(&rollback_args(&name(node), record));
        println!("{}", captured.stderr());
        rollback_end(node, captured.stderr().lines(), captured.success())
    }

    fn run(&self, args: &[String]) -> Captured {
        self.context
            .run(
                Invocation::new(self.colmena.program(), args, LONG_TIMEOUT)
                    .cwd(Some(&self.hive))
                    .max_output(MAX_OUTPUT),
            )
            .unwrap()
    }

    fn flake(&self) -> String {
        self.hive.to_string_lossy().into_owned()
    }
}

pub fn name(node: &str) -> NodeName {
    node.parse().unwrap()
}

fn path_from(variable: &str) -> PathBuf {
    std::env::var_os(variable)
        .unwrap_or_else(|| panic!("{variable} is not set"))
        .into()
}
