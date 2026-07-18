use menv::require_envs;

require_envs! {
    (assert_env_vars, any_set, gen_help);
    port, "PORT", u16, "The port to run the server on";
    config_path, "CONFIG_PATH", String, "Path to the config file";
    log_level, "RUST_LOG", String, "Log level for the graphQl server";
}
