#![allow(unused_imports)]
use std::net::{TcpListener, TcpStream};
use std::io::{Read, Write};

 fn main() {
     // You can use print statements as follows for debugging, they'll be visible when running tests.
     println!("Logs from your program will appear here!");
 
     // Uncomment the code below to pass the first stage
     
      let listener = TcpListener::bind("127.0.0.1:6379").unwrap();
     
      for stream in listener.incoming() {
          match stream {
              Ok(stream) => {
                  //println!("accepted new connection");
                handle_write(stream);
              }
              Err(e) => {
                  println!("error: {}", e);
              }
          }
      };
}

fn handle_write(mut stream: TcpStream) {
    let out = "+PONG\r\n";

    stream.write_all(out.as_bytes());
}
