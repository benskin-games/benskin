#![doc = include_str!("../README.md")]

pub mod adapters;
pub mod cache;
pub mod domain;
#[cfg(any(test, feature = "testkit"))]
pub mod memory;
pub mod plugin;
pub mod ports;
pub mod usecase;
