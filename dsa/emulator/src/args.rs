use std::{fs, path::PathBuf};

use clap::{Parser, ValueEnum};
use serde::{Deserialize, Serialize};

use crate::{MemoryMap, RandomAccessMemory, config::IoMapping, io::DeviceId};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct DsaArgs {
    /// Memory map to use on boot.
    /// Overrides default value.
    #[arg(long = "mmap")]
    memory_map: Option<PathBuf>,

    #[arg(long = "bin")]
    binary: Option<PathBuf>,

    #[arg(long = "iomap")]
    io_map: Option<PathBuf>,

    #[arg(value_enum, long = "mem", default_value = "bulk-alloc")]
    pub memory_bank: MemoryBank,
}

impl DsaArgs {
    pub fn get_memory_map(&self) -> MemoryMap {
        self.memory_map
            .as_ref()
            .and_then(|m| {
                fs::read_to_string(m)
                    .ok()
                    .and_then(|map| ron::from_str(&map).ok())
            })
            .unwrap_or_else(|| {
                ron::from_str(include_str!("./config/default/dsa.mmap.ron")).unwrap()
            })
    }

    pub fn get_binary(&self) -> Option<Vec<u8>> {
        self.binary
            .clone()
            .and_then(|path| Some(fs::read(path).unwrap()))
    }

    pub fn get_io_map(&self) -> Vec<IoMapping> {
        self.io_map
            .as_ref()
            .and_then(|m| {
                fs::read_to_string(m)
                    .ok()
                    .and_then(|map| ron::from_str(&map).ok())
            })
            .unwrap_or_else(|| {
                ron::from_str(include_str!("./config/default/dsa.iomap.ron")).unwrap()
            })
    }
}

#[derive(Debug, Clone, ValueEnum, Default)]
pub enum MemoryBank {
    #[cfg(feature = "mainstore-bulkalloc")]
    #[default]
    BulkAlloc,
    #[cfg(feature = "mainstore-arraymap")]
    ArrayMap,
    #[cfg(feature = "mainstore-hashmap")]
    HashMap,
    #[cfg(feature = "mainstore-prealloc")]
    PreAlloc,
    #[cfg(feature = "mainstore-stackarray")]
    StackArray,
}
