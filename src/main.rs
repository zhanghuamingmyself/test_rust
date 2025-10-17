use actix_web::{post, web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};

// 定义请求/响应数据结构（自动支持JSON序列化/反序列化）
#[derive(Debug, Serialize, Deserialize)]
struct Person {
    name: String,  // 姓名（字符串类型）
    age: u32       // 年龄（无符号整数类型）
}

// 定义POST接口：路径为"/person"，接收JSON并返回相同JSON
#[post("/person")]
async fn handle_person(person: web::Json<Person>) -> impl Responder {
    // 返回接收到的JSON数据（实际场景可在此添加业务逻辑，如数据验证、存储等）
    HttpResponse::Ok().json(person.0)
}

#[actix_web::main]  // Actix-web异步运行时入口
async fn main() -> std::io::Result<()> {
    // 启动HTTP服务器，绑定到本地8080端口
    HttpServer::new(|| {
        App::new()
            .service(handle_person)  // 注册接口路由
    })
    .bind(("127.0.0.1", 8080))?  // 绑定地址和端口
    .run()  // 启动服务器
    .await
}
