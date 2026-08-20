use std::io::Result;

use zenith_grpc_build::Config;

fn main() -> Result<()> {
    Config::new().compile(&["./proto/routeguide.proto"], &["./proto"])
}
