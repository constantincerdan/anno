use std::env;

pub fn load() {
    dotenv::dotenv().ok();
}

pub fn get(var_name: &str) -> anyhow::Result<String> {
    env::var(var_name).map_err(|_| anyhow::anyhow!("{} input must be set", var_name.to_lowercase()))
}

pub fn get_optional(var_name: &str) -> Option<String> {
    env::var(var_name).ok().filter(|val| !val.is_empty())
}
