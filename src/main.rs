use std::mem;

use serde::{Deserialize, Serialize};
use serde_json::json;
use specta::{Type, TypeCollection};

// TODO: Seal variants?
#[derive(Type)]
pub enum RpcMessage<I, O> {
    Input(I),
    Output(O),
    #[serde(skip)]
    Empty,
}

impl<I, O> RpcMessage<I, O> {
    pub async fn handle(&mut self, handler: impl AsyncFn(I) -> O) {
        *self = match mem::replace(self, Self::Empty) {
            RpcMessage::Input(i) => RpcMessage::Output(handler(i).await),
            RpcMessage::Output(o) => RpcMessage::Output(o),
            RpcMessage::Empty => unreachable!(),
        };
    }
}

impl<I, O: Serialize> Serialize for RpcMessage<I, O> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            RpcMessage::Input(_) => todo!(), // TODO: Proper error
            RpcMessage::Output(m) => m.serialize(serializer),
            RpcMessage::Empty => unreachable!(),
        }
    }
}

impl<'de, I: Deserialize<'de>, O> Deserialize<'de> for RpcMessage<I, O> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Ok(RpcMessage::Input(I::deserialize(deserializer)?))
    }
}

#[derive(Type, Serialize, Deserialize)]
pub enum Rpc {
    Echo(RpcMessage<String, String>),
    LogOnServer(RpcMessage<String, ()>),
}

impl Rpc {
    pub async fn handle(&mut self) {
        match self {
            Rpc::Echo(m) => m.handle(echo).await,
            Rpc::LogOnServer(m) => m.handle(log_on_server).await,
        }
    }
}

async fn echo(input: String) -> String {
    format!("Hello, {input}")
}

async fn log_on_server(msg: String) {
    println!("Message from client: {msg}");
}

#[tokio::main]
async fn main() {
    specta_typescript::Typescript::new()
        .export_to("./bindings.ts", TypeCollection::default().register::<Rpc>())
        .unwrap();

    let input = json!({ "Echo": "Oscar" });
    let mut rpc = Rpc::deserialize(input).unwrap();
    rpc.handle().await;
    let result = serde_json::to_string_pretty(&rpc).unwrap();
    println!("{result}");

    let input = json!({ "LogOnServer": "Hello From Server" });
    let mut rpc = Rpc::deserialize(input).unwrap();
    rpc.handle().await;
    let result = serde_json::to_string_pretty(&rpc).unwrap();
    println!("{result}");
}
