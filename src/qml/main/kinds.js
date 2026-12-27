.pragma library

// Rust owns these values (validate types, package search, change checks).
const editorBool = "bool";
const editorInt = "int";
const editorFloat = "float";
const editorString = "string";
const editorText = "text";
const editorPath = "path";
const editorEnum = "enum";
const editorList = "list";
const editorPackage = "package";
const editorRaw = "raw";

const commandSearching = "searching";
const commandDownloading = "downloading";
const commandMissingIndex = "missing-index";
const commandError = "error";

const checkPending = "pending";
const checkOk = "ok";
const checkInvalid = "invalid";
const checkFailed = "failed";
const checkUnknown = "unknown";

const outcomeOk = "ok";
const outcomeFailed = "failed";
const outcomeCancelled = "cancelled";

const stopDeclined = "declined";
const stopNoRights = "no-rights";
const stopWentBack = "went-back";

const appliedNextBoot = "next-boot";
const appliedUntilReboot = "until-reboot";
const appliedOlderRuns = "older-runs";
const appliedGone = "gone";

const importIdle = "";
const importChecking = "checking";
const importImported = "imported";
const importMissing = "missing";
const importFailed = "failed";

const valueLoading = "loading";
const valueReady = "ready";
const valueError = "error";
const valueUnknown = "unknown";

const stagedSet = "set";
const stagedReset = "reset";
const stagedManaged = "managed";
const stagedAdd = "add";
const stagedRemove = "remove";

const inputFollows = "follows";
const inputChecking = "checking";
const inputUnknown = "unknown";
const inputAvailable = "available";
const inputUpToDate = "up-to-date";
const inputNotCheckable = "not-checkable";
const inputFailed = "failed";
const inputCancelled = "cancelled";

const appsLoading = "loading";
const appsAbsent = "absent";
const appsWaiting = "waiting";
const appsReady = "ready";
const appsFailed = "failed";

const functionsReady = "ready";
const functionsMissing = "missing";
const functionsError = "error";

// FleetProblem::kind (hub/fleet/problem.rs).
const fleetMissing = "missing";
const fleetOutdated = "outdated";
