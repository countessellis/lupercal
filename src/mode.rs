use std::{env::{args,Args},fmt,str::FromStr};

use crate::util;

///////////// Mode

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Mode {
  Server,
  Client,
  Proxy,
  Convert,
  Help,
  Version,
}

impl Default for Mode {
  fn default() -> Self {
    let bin_name: String = util::bin_name();
    let bin_name: &str = if let Some(index) = bin_name.find(".") { &bin_name[..index] } else { &bin_name };
    let mode: &str = if let Some(index) = bin_name.find("-") { &bin_name[index+1..] } else { "client" };
    match mode {
      "server"  => Mode::Server,
      "client"  => Mode::Client,
      "proxy"   => Mode::Proxy,
      "convert" => Mode::Convert,
      _         => Mode::Client,
    }
  }
}

impl FromStr for Mode {
  type Err = &'static str;
  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s {
      "server"  => Ok(Mode::Server),
      "client"  => Ok(Mode::Client),
      "proxy"   => Ok(Mode::Proxy),
      "convert" => Ok(Mode::Convert),
      "help"    => Ok(Mode::Help),
      "version" => Ok(Mode::Version),
      _         => Ok(Mode::Client),
    }
  }
}

impl fmt::Display for Mode {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    let mode: &str = match self {
      Mode::Server  => "server",
      Mode::Client  => "client",
      Mode::Proxy   => "proxy",
      Mode::Convert => "convert",
      Mode::Help    => "help",
      Mode::Version => "version",
    };
    write!(f, "{}",mode)
  }
}

impl Mode {
  pub(crate) fn mode() -> Mode {
    log::debug!("Getting mode from arguments.");
    let mut args: Args = args();
    while let Some(arg) = args.next() {
      match arg.as_str() {
        "--mode" => match args.next() {
          Some(mode) => match Mode::from_str(mode.as_str()) {
            Ok(mode) => return mode,
            Err(_)   => return Default::default(),
          },
          None        => {},
        },
        "--help"|"-h"    => return Mode::Help,
        "--version"|"-V" => return Mode::Version,
        _ => {},
      }
    }
    Default::default()
  }
}

