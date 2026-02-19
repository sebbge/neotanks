use engine::entity::bullet::factory::*;

use crate::modules::bullet::*;

// pub struct Bullet;
// impl BulletFactory for Bullet {
//   const MODEL: BulletModel = BulletModel {
//     weak: false,
//     speed: 400.0,
//     speed_f: 1.0,
//     health: 2.0,
//     health_f: 1.0,
//     damage: 2.0,
//     damage_f: 1.0,
//     mass: 24.0,
//     bbox: RPoly::circle(10.0),

//     modules: &[mod_!(Projectile)],
//   };

//   fn spawn(tid: u32, pos: Vec2, name: String) -> Bullet {
//     Self::MODEL.create(tid, pos, name, color, 0)
//   }
// }
