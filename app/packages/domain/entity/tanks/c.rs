use super::*;
// ============================ //

pub struct OctoTank;
impl OctoTank {
  const BULLET: BulletModel = BulletModel { damage: 0.65, ..Standard::BULLET };

  const fn cannon(angle: f32, secondary: bool) -> CannonModel {
    CannonModel { bullet: &Self::BULLET, secondary, ..Standard::aimed(angle) }
  }
}
impl TankFactory for OctoTank {
  const MODEL: TankModel = TankModel {
    mid: 5,
    traits: TankTraits::PLAYABLE.tagged(role::FLANK.with(role::SPRAY)),
    cannons: &[
      Self::cannon(-45.0, true),
      Self::cannon(45.0, true),
      Self::cannon(-135.0, true),
      Self::cannon(135.0, true),
      Self::cannon(180.0, false),
      Self::cannon(-90.0, false),
      Self::cannon(90.0, false),
      Self::cannon(0.0, false),
    ],
    ..Standard::TANK
  };
}
