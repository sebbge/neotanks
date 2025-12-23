use engine::{
  entity::{
    BoundingBox, EntityBase,
    bullet::{Bullet, BulletData, BulletFactory},
    stat_scale,
    tank::TankData,
  },
  types::{InvMass, Radius, Vec2},
};

mod behaviors;

pub struct BasicBullet(pub Radius);
impl BulletFactory for BasicBullet {
  fn create(&self, tank_data: &TankData, pos: Vec2, vel: Vec2) -> Bullet {
    let speed = 300.0;
    let damage = 5.0;
    let health = 1.0;

    let vel = vel * stat_scale(speed, tank_data.stats.bullet_speed, 1.0);
    let health = stat_scale(health, tank_data.stats.bullet_penetration, 1.0);
    let damage = stat_scale(damage, tank_data.stats.bullet_damage, 3.0);

    let base = EntityBase {
      id: crate::bullet_id(),
      pos,
      vel,
      angle: 0.0,
      mass: InvMass::new(1.0),
      color: tank_data.color,
      health,
      max_health: health,
      damage,
      bbox: BoundingBox::circle(self.0),
    };

    let owner_id = tank_data.id;
    let data = BulletData::new(base, owner_id);

    Bullet::new(data, behaviors::Projectile, behaviors::Decay)
  }
}
