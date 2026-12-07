use clap::{Args, Parser, Subcommand};
use serde::Deserialize;
use std::error::Error;

#[derive(Debug, Deserialize)]
struct CurrencieData {
    iso_code: String,
    name: String,
}

#[derive(Debug, Deserialize)]
struct CurrencieResponseData {
    quote: String,
    rate: f64,
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    ///Disaplay available currencies list
    Currencies,
    ///Get rate conversion between currencies
    Rate(RateArgs),
    ///Convert a value between currencies
    Convert(ConvertArgs),
}

#[derive(Args)]
struct RateArgs {
    ///Currency name to convert from
    from: String,

    ///Currency names to convert to
    to: Option<Vec<String>>,
}

#[derive(Args)]
struct ConvertArgs {
    ///Value to convert
    value: f64,
    ///Currency name to convert from
    from: String,

    ///Currency names to convert to
    to: Vec<String>,
}

fn main() -> Result<(), Box<dyn Error>> {
    dotenv::dotenv().ok();
    let db_url = std::env::var("BASE_URL").expect("BASE_URL must be set");
    let cli = Cli::parse();

    match &cli.command {
        Commands::Currencies => {
            let resp: Vec<CurrencieData> =
                reqwest::blocking::get(format!("{db_url}currencies"))?.json()?;
            for currenciedata in resp {
                println!("{}: {}", currenciedata.iso_code, currenciedata.name);
            }
            Ok(())
        }
        Commands::Rate(args) => {
            let resp: Vec<CurrencieResponseData>;
            if !args.to.is_none() {
                let to_args = args
                    .to
                    .as_ref()
                    .map(|values| values.join(","))
                    .unwrap_or_default();
                resp = reqwest::blocking::get(format!(
                    "{db_url}rates?base={}&quotes={}",
                    args.from, to_args
                ))?
                .json()?;
            } else {
                resp = reqwest::blocking::get(format!(
                    "{db_url}rates?base={from}",
                    from = args.from,
                ))?
                .json()?;
            }

            for currenciedata in resp {
                println!(
                    "1 {} equals {:.2} {} ",
                    args.from, currenciedata.rate, currenciedata.quote
                );
            }

            Ok(())
        }
        Commands::Convert(args) => {
            let to_args = args.to.join(",");
            let resp: Vec<CurrencieResponseData> = reqwest::blocking::get(format!(
                "{db_url}rates?base={from}&quotes={to}",
                from = args.from,
                to = to_args
            ))?
            .json()?;

            for currenciedata in resp {
                println!(
                    "{} {} equals {:.2} {} ",
                    args.value,
                    args.from,
                    currenciedata.rate * args.value,
                    currenciedata.quote
                );
            }

            Ok(())
        }
    }
}
