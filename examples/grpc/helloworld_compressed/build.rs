use std::io::Result;

use zenith_grpc_build::compile_protos;

fn main() -> Result<()> {
    compile_protos(&["./proto/helloworld.proto"], &["./proto"])
}
