use std::fmt;
use std::collections::HashMap;

use crate::util;

//use crate::collections::{Config,Fields};
use crate::collections::Fields;

use crate::defaults::*;

///////////// Help

#[derive(Debug,Clone)]
pub(crate) struct Help {
  //config: Config,
}

impl fmt::Display for Help {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    let details: Vec<String> = vec![
      format!("  --mode <MODE>                       Mode to run in (default: {}, choices: {})",DEFAULT_MODE,MODE_LIST.join(", ")),
      format!(""),
      format!(""),
      format!(" Client:"),
      format!(""),
      format!("  --mode client                       Client mode."),
      format!("  --config [config file]              Config file setting any of the other options."),
      format!("  --cache  [cache directory]          Specify a custom cache directory."),
      format!("  --store  [key store directory]      Specify a custom key store directory, defaults as store under the cache."),
      format!("  --name   [username@host or email]   The client name, used in the client certificate."),
      format!("  --proxy  [proxy server name]        The hostname of a proxy server if required."),
      format!("  --allow  [list of hostnames]        If present, limits client requests to only hostnames in the list, useful for kiosk style usage. Comma separated."),
      format!("  --deny   [list of hostnames]        If present, blocks client requests that are to hostnames in the list, useful to block undesirable sites. Comma separated."),
      format!("  --lock                              Lock the private key, requiring passprase on future runs."),
      format!("  --unlock                            Unlock the private key, to not require passprase on future runs (warning, insecure mode)."),
      format!("  --config [config file]              Config file setting any of the other options."),
      format!(""),
      format!(" Server:"),
      format!(""),
      format!("  --mode server                       Server mode."),
      format!("  --name   [server hostname]          The server hostname, used in the server certificate, and the hostname requests are requested for."),
      format!("  --config [config file]              Config file setting any of the other options."),
      format!("  --cache  [cache directory]          Specify a custom cache directory."),
      format!("  --store  [key store directory]      Specify a custom key store directory, defaults as store under the cache."),
      format!("  --source [source]                   The directory to pull content from, or alternatively and http, https, or gemini URL to pull from."),
      format!("  --listen [IP address]               Specify a specific IP address to listen on."),
      format!("  --lock                              Lock the private key, requiring passprase on future runs."),
      format!("  --unlock                            Unlock the private key, to not require passprase on future runs (warning, insecure mode)."),
      format!("  --name   [proxy hostname]           The proxy hostname, used in the proxy certificate."),
      format!(""),
      format!(" Proxy:"),
      format!(""),
      format!("  --mode proxy                        Proxy mode."),
      format!("  --config [config file]              Config file setting any of the other options."),
      format!("  --cache  [cache directory]          Specify a custom cache directory."),
      format!("  --store  [key store directory]      Specify a custom key store directory, defaults as store under the cache."),
      format!("  --allow  [list of hostnames]        If present, limits proxy requests to only hostnames in the list. Comma separated."),
      format!("  --deny   [list of hostnames]        If present, blocks proxy requests that are to hostnames in the list. Comma separated."),
      format!("  --lock                              Lock the private key, requiring passprase on future runs."),
      format!("  --unlock                            Unlock the private key, to not require passprase on future runs (warning, insecure mode)."),
      format!(""),
      format!(" Convert:"),
      format!(""),
      format!("  --mode convert                      Convert mode."),
      format!("  --in [gemini directory]             Gemini capsule directory to convert."),
      format!("  --out [HTML directory]              HTML directory to place the converted site into."),
      format!(""),
      format!("  --help | -h                          Display this help message"),
      format!("  --version | -V                       Display version"),
    ];
    let fields: Fields = Fields::new(&HashMap::from([
      //("RUNAS",config.get("ranas")),
      ("RUNAS",util::bin_name()),
      ("DESCRIPTION",DESCRIPTION.to_string()),
      ("DETAILS",details.join("\n")),
      ("COPYRIGHT",COPYRIGHT.to_string()),
      ("AUTHORS",AUTHORS.to_string()),
    ]));
    let help: String = util::render(&HELP_TEMPLATE.to_string(),&fields);
    write!(f, "{}",help)
  }
}

impl Help {
  //pub(crate) fn new(config: &Config) -> Help {
  //  Help { config: config.clone() }
  //}
  pub(crate) fn new() -> Self {
    Self {}
  }
}

