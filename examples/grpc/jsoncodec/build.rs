use std::io::Result;

use zenith_grpc_build::Config;

fn main() -> Result<()> {
    Config::new()
        .codec("::zenith_grpc::codec::JsonCodec")
        .type_attribute(".", "#[derive(serde::Deserialize, serde::Serialize)]")
        .compile(&["./proto/helloworld.proto"], &["./proto"])
}
