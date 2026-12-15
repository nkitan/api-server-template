use crate::make_config;
use std::borrow::Cow;

#[derive(Clone, Debug)]
pub struct EnvironmentVariables {
    pub database_host: Cow<'static, str>,
    pub database_port: Cow<'static, str>,
    pub database_creds: Cow<'static, str>,
    pub database_name: Cow<'static, str>,
    pub port: Cow<'static, str>,
    pub secret: Cow<'static, str>,
    pub hostname: Cow<'static, str>,
    pub max_pool_connections: Cow<'static, str>,
    pub kc_client_id: Cow<'static, str>,
    pub kc_client_secret: Cow<'static, str>,
    pub kc_server_addr: Cow<'static, str>,
    pub kc_realm: Cow<'static, str>,
    pub kc_login_path: Cow<'static, str>,
}

make_config!(EnvironmentVariables {
    database_host: Cow<'static, str>,
    database_port: Cow<'static, str>,
    database_creds: Cow<'static, str>,
    database_name: Cow<'static, str>,
    port: Cow<'static, str>,
    secret: Cow<'static, str>,
    hostname: Cow<'static, str>,
    max_pool_connections: Cow<'static, str>,
    kc_client_id: Cow<'static, str>,
    kc_client_secret: Cow<'static, str>,
    kc_server_addr: Cow<'static, str>,
    kc_realm: Cow<'static, str>,
    kc_login_path: Cow<'static, str>,
});
