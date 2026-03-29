#![allow(dead_code)]

#[derive(Debug, Clone, Copy)]
pub struct AgentId(pub u64);

pub trait Agent {
    fn id(&self) -> AgentId;
}
