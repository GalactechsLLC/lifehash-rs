use lifehash_bin::parse_cli;
use lifehash_bin::run;
use std::io::Error;

#[cfg(not(tarpaulin_include))]
fn main() -> Result<(), Error> {
    run(parse_cli()?)
}
