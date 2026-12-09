use bevy::prelude::*;
use parry2d::partitioning::{Bvh, BvhWorkspace};

#[derive(Resource)]
pub struct CollisionWorld {
    pub(super) bvh_workspace: BvhWorkspace,
    pub(super) bvh: Bvh,
    pub(super) optimize_incremental: usize,
}

impl CollisionWorld {
    pub(super) fn new() -> Self {
        Self {
            bvh_workspace: BvhWorkspace::default(),
            bvh: Bvh::default(),
            optimize_incremental: 5,
        }
    }

    pub fn set_optimize_incremental(&mut self, optimize_incremental: usize) {
        self.optimize_incremental = optimize_incremental;
    }

    pub fn optimize_incremental(&self) -> usize {
        self.optimize_incremental
    }

    pub fn bvh(&self) -> &Bvh {
        &self.bvh
    }
}
