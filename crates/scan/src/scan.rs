use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::trim::trim;
use crate::walk::{self, Level, Walk};
use crate::{ScanError, ScanLimits, ScanNode};

pub fn scan(
    root: &Path,
    snapshot: Option<&Path>,
    mounts: &[PathBuf],
    limits: ScanLimits,
) -> Result<ScanNode, ScanError> {
    let open = |dir: &Path| {
        rustix::fs::open(dir, walk::DIR_FLAGS, rustix::fs::Mode::empty()).map_err(|err| {
            ScanError::Open {
                path: dir.to_owned(),
                source: err.into(),
            }
        })
    };

    let fd = open(root)?;
    let device = rustix::fs::fstat(&fd)
        .map_err(|err| ScanError::Open {
            path: root.to_owned(),
            source: err.into(),
        })?
        .st_dev;

    let snapshot = snapshot.map(open).transpose()?;

    let relative: HashSet<PathBuf> = mounts
        .iter()
        .filter_map(|mount| mount.strip_prefix(root).ok())
        .filter(|rel| !rel.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .collect();

    let mut walk = Walk::new(device, &relative, limits);
    let mut node = walk.dir(
        fd,
        &Level {
            rel: Path::new(""),
            snapshot: snapshot.as_ref(),
            depth: 0,
        },
    );

    trim(&mut node, &limits);
    "/".clone_into(&mut node.name);
    Ok(node)
}
