.pragma library

// Rust has the packages (crates/devshell) and a test for the names.
function title(name) {
    switch (name) {
    case "empty":
        return qsTranslate("DevShellsPage", "Empty");
    case "rust":
        return qsTranslate("DevShellsPage", "Rust");
    case "python":
        return qsTranslate("DevShellsPage", "Python");
    case "javascript":
        return qsTranslate("DevShellsPage", "JavaScript");
    case "go":
        return qsTranslate("DevShellsPage", "Go");
    case "cpp":
        return qsTranslate("DevShellsPage", "C and C++");
    case "java":
        return qsTranslate("DevShellsPage", "Java");
    }

    return "";
}
