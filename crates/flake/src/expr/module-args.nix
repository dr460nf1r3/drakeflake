system: {
  inherit (system.options._module.args) files;
  takes_inputs = system._module.specialArgs ? inputs;
  has_home_manager = system.options ? home-manager.sharedModules;
}
