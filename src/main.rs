use axum::{
    routing::get,     // define rotas GET
    Router,           // define as rotas da API
    Json,             // retorna JSON
    extract::State,   // extrai o "estado" (ex: conexão com banco) para dentro da rota
};
use serde::Serialize; // macro para transformar struct em JSON
use sqlx::mysql::MySqlPoolOptions; 
use std::net::SocketAddr; // endereço do servidor
use tokio::net::TcpListener; 
use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use dotenv::dotenv;
use std::env;

#[derive(Serialize, Debug, sqlx::FromRow, sqlx::Type, sqlx::Decode)]
struct Employee {
    id: i32,
    name: String,
    cpf: String,
    email: String,
    telephone: String,
    wage: Decimal,
    created_at: Option<NaiveDateTime>, // pode vir null -> Option<>
    updated_at: Option<NaiveDateTime>,
    status: String,
    source: String,
    department_id: i32,
    gender_id: i32,
}

// rota padrão
async fn health_check() -> &'static str {
    "servidor ok"
}

// Handler da rota
async fn list_all_employees(
    State(pool): State<sqlx::MySqlPool>, // injeta a pool de coneão com o banco
) -> Json<Vec<Employee>>{
    let employees = sqlx::query_as::<_, Employee>(
        "SELECT * FROM tbl_employees",
    )
    .fetch_all(&pool)
    .await
    .expect("Erro ao buscar os usuários no banco de dados");

    Json(employees)
}

// Configuração da api
#[tokio::main]
async fn main(){

    dotenv().ok();

    let database_url = env::var("DATABASE_URL")
        .expect("variável de ambiente não configurada no .env");

    let pool = MySqlPoolOptions::new()
    .max_connections(5) // máximo de conexões abertas no pool
    .connect(&database_url)
    .await
    .expect("Erro ao conectar no banco");

let app = Router::new()
    .route("/", get(health_check)) 
    .route("/employees", get(list_all_employees))
    .with_state(pool);

    // definindo o endereço do servidor (127.0.0.1:3000)
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("🚀 servidor rodando em http://{}", addr);

    // inicia o servidor
    let listener = TcpListener::bind(addr)
        .await
        .unwrap();

    axum::serve(listener, app)
        .await
        .unwrap();
}