// SPDX-License-Identifier: GPL-2.0

//! Starter Rust kernel module for JerasolOS Orbit Edition.

use kernel::prelude::*;

module! {
    type: OrbitHello,
    name: "orbit_hello",
    author: "Jerasol",
    description: "Starter Rust GPL-2.0 driver module for JerasolOS Orbit Edition",
    license: "GPL",
}

struct OrbitHello;

impl kernel::Module for OrbitHello {
    fn init(_module: &'static ThisModule) -> Result<Self> {
        pr_info!("jerasol_orbit: rust hello module loaded\n");
        Ok(OrbitHello)
    }
}

impl Drop for OrbitHello {
    fn drop(&mut self) {
        pr_info!("jerasol_orbit: rust hello module unloaded\n");
    }
}
