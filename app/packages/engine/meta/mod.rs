pub use crate::world::rules;

mod x_factory {
  pub use crate::entity::mod_;
  pub use crate::types::*;
}
pub mod tank_factory {
  pub use super::x_factory::*;
  pub use crate::entity::tank::{
    Tank,
    cannon::{CannonModel, CannonPart},
    factory::*,
  };
  pub use crate::types::Paint;
}
pub mod bullet_factory {
  pub use super::x_factory::*;
  pub use crate::entity::bullet::{Bullet, factory::*};
}
pub mod shape_factory {
  pub use super::x_factory::*;
  pub use crate::entity::shape::{Shape, factory::*};
}

mod x_module {
  pub use crate::entity::{EntityModule, ModuleAction};
  pub use crate::types::*;
  pub use crate::world::rules::{Base, WorldRules};
  pub use crate::world::{Ctx, Effect, Effects, sim::Step};
}
pub mod common_module {
  pub use super::x_module::*;
  pub use crate::entity::Entity;
}
pub mod tank_module {
  pub use super::x_module::*;
  pub use crate::entity::bullet::{BulletData, ShotProfile, factory::Claim};
  pub use crate::entity::shape::ShapeData;
  pub use crate::entity::tank::{
    TankData,
    factory::{Tags, TankTraits},
    module::*,
  };
  pub use crate::world::View;
  pub use crate::world::sim::{Perception, SeenBullet, SeenShape, SeenTank};
}
pub mod bullet_module {
  pub use super::x_module::*;
  pub use crate::entity::bullet::{BulletCtx, BulletData, Owner, module::*};
  pub use crate::world::sim::{Perception, SeenShape, SeenTank};
}
pub mod shape_module {
  pub use super::x_module::*;
  pub use crate::entity::shape::{ShapeData, module::*};
  pub use crate::world::sim::{Perception, SeenTank};
}
