use com_backend::db;




#[tokio::main]
async fn main() {
    let pool=db::create_pool().await;
    println!("DB connected to database");


    println!("h3llo world");

    
}