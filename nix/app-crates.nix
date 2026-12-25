{ isLinux }:
[
  "--workspace"
  "--exclude"
  "drakeflake-lint"
  "--exclude"
  "drakeflake-functions"
  "--exclude"
  (if isLinux then "drakeflake-tray-macos" else "drakeflake-tray")
]
++ (
  if isLinux then
    [ ]
  else
    [
      "--exclude"
      "drakeflake-krunner"
    ]
)
