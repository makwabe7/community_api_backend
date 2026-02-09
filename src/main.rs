use sqlx::postgres::PgPoolOptions;
use std::env;
use dotenv::dotenv;

#[tokio::main]
async fn main() {
    println!("h3llo world");
    dotenv().ok();
    let database_url=env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool=PgPoolOptions::new()
    .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Error connecting to database");
    println!("Loaded database");
    
}

