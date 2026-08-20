use zenith::{listener::TcpListener, middleware::Tracing, EndpointExt, Server};
use zenith_grpc::{Request, Response, RouteGrpc, Status};

zenith_grpc::include_proto!("helloworld");

struct GreeterService;

impl Greeter for GreeterService {
    async fn say_hello(
        &self,
        request: Request<HelloRequest>,
    ) -> Result<Response<HelloReply>, Status> {
        let reply = HelloReply {
            message: format!("Hello {}!", request.into_inner().name),
        };
        Ok(Response::new(reply))
    }
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    if std::env::var_os("RUST_LOG").is_none() {
        std::env::set_var("RUST_LOG", "zenith=debug");
    }
    tracing_subscriber::fmt::init();

    Server::new(TcpListener::bind("0.0.0.0:3000"))
        .run(
            RouteGrpc::new()
                .add_service(GreeterServer::new(GreeterService))
                .with(Tracing),
        )
        .await
}
