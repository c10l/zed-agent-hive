//! Hive Module
//! 
//! Core Hive operations ported from hive-core

mod types;
mod feature;
mod plan;
mod task;
mod status;
mod context;
mod skill;
mod worktree;
mod merge;

pub use types::*;
pub use feature::FeatureService;
pub use plan::PlanService;
pub use task::{TaskService, SyncResult};
pub use status::{StatusService, FeatureStatusInfo, FeatureSummary};
pub use context::{ContextService, ContextFile, ContextFileInfo};
pub use skill::{SkillService, Skill, SkillInfo};
pub use worktree::{WorktreeService, WorktreeInfo};
pub use merge::{MergeService, MergeStrategy, MergeResult};
