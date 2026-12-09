use bevy::prelude::*;
use parry2d::partitioning::{Bvh, BvhWorkspace};

#[derive(Resource)]
pub struct CollisionWorld {
    pub(super) bvh_workspace: BvhWorkspace,
    pub(super) bvh: Bvh,
    pub(super) optimize_incremental: usize,
}

impl CollisionWorld {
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
