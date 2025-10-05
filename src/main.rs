use axum::{
    Router,
    response::Html,
    routing::{delete, get, patch, post, put},
};
use reqwest; // 使用 reqwest
use tower_http::services::ServeDir;

#[tokio::main] // 在 main 標記使用 tokio 處理非同步
async fn main() -> anyhow::Result<()> {
    /*
    // 在 main 前面加上 async
    let url = "https://pm.shiny.com.tw/charts.php?fbclid=IwY2xjawNPFGZleHRuA2FlbQIxMABicmlkETFBaEdqekFTWWJQblMzZUplAR43fZWZ5Elwp_MvhzKGSOEbBE00hxXLXkgCgALWLPkQYvnQ-joIUD5rrftoag_aem_jpZ9U4DZfif8vkK--3JEYg"; // 連結的 URL
    let response = reqwest::get(url).await.unwrap(); // 使用 get
    let body = response.text().await.unwrap(); // 將 response 轉成可辨識的文字

    println!("{}", body); // 印出 body
    */

    let static_files_service = ServeDir::new("static").not_found_service(get(|| async {
        Html("<h1>404 Not Found</h1><p>The requested page does not exist.</p>")
    }));

    // --- API Routes ---
    let api_routes = Router::new();

    // --- Main Application Router ---
    let app = Router::new()
        .nest("/api", api_routes)
        .fallback_service(static_files_service);

    // --- Start Server ---
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("Server listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await?;
    Ok(())
}
