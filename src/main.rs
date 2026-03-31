mod handlers;
mod commands;
use handlers::run_tests_handler;
use std::env;
use axum::{routing::get, Router};
use tokio;

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    let address = env::var("ADDRESS").unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let bind_addr = format!("{}:{}", address, port);

    let app = Router::new()
        .route("/run_tests", get(run_tests_handler));
    let listener = tokio::net::TcpListener::bind(&bind_addr).await.expect("Error al bindear");

    println!("Server corriendo en {}", bind_addr);

    axum::serve(listener, app).await.expect("Error al iniciar el servidor");
    // exist_path();

    // let repo = Repository::open("gastik_test_repo").expect("Error al abrir repositorio");

    // let branch = get_current_branch(&repo);
    // println!("Rama actual: {}", branch);

    // let test_passed = run_tests();
    // if test_passed {
    //     println!("✅ tests pasados exitosamente");
    // } else {
    //     print!("❌ tests fallaron");
    //     std::process::exit(1)
    // }
}
