pub mod tank {
  use engine::world::TankUpdate;

  pub const TANK_F_POS: u8 = 1 << 0;
  pub const TANK_F_ANGLE: u8 = 1 << 1;
  pub const TANK_F_RECOILS: u8 = 1 << 2;
  pub const TANK_F_HEALTH: u8 = 1 << 3;
  pub const TANK_F_PROGRESS: u8 = 1 << 4;
  pub const TANK_F_PROPS: u8 = 1 << 5;
  pub const TANK_F_STATIC: u8 = 1 << 6;

  #[inline]
  pub fn set_to_mask(set: u8) -> u8 {
    let mut mask = 0u8;

    if set & (1 << TankUpdate::Pos as u8) != 0 {
      mask |= TANK_F_POS;
    }
    if set & (1 << TankUpdate::Angle as u8) != 0 {
      mask |= TANK_F_ANGLE;
    }
    if set & (1 << TankUpdate::Recoils as u8) != 0 {
      mask |= TANK_F_RECOILS;
    }
    if set & (1 << TankUpdate::Health as u8) != 0 {
      mask |= TANK_F_HEALTH;
    }
    if set & (1 << TankUpdate::Progress as u8) != 0 {
      mask |= TANK_F_PROGRESS;
    }
    if set & (1 << TankUpdate::Props as u8) != 0 {
      mask |= TANK_F_PROPS;
    }
    if set & (1 << TankUpdate::Static as u8) != 0 {
      mask |= TANK_F_STATIC;
    }

    mask
  }
}

pub mod bullet {
  use engine::world::BulletUpdate;

  pub const BULLET_F_POS: u8 = 1 << 0;
  pub const BULLET_F_ANGLE: u8 = 1 << 1;
  pub const BULLET_F_STATIC: u8 = 1 << 2;

  #[inline]
  pub fn set_to_mask(set: u8) -> u8 {
    let mut mask = 0u8;

    if set & (1 << BulletUpdate::Pos as u8) != 0 {
      mask |= BULLET_F_POS;
    }
    if set & (1 << BulletUpdate::Angle as u8) != 0 {
      mask |= BULLET_F_ANGLE;
    }
    if set & (1 << BulletUpdate::Static as u8) != 0 {
      mask |= BULLET_F_STATIC;
    }

    mask
  }
}

pub mod shape {
  use engine::world::ShapeUpdate;

  pub const SHAPE_F_POS: u8 = 1 << 0;
  pub const SHAPE_F_ANGLE: u8 = 1 << 1;
  pub const SHAPE_F_HEALTH: u8 = 1 << 2;
  pub const SHAPE_F_STATIC: u8 = 1 << 3;

  #[inline]
  pub fn set_to_mask(set: u8) -> u8 {
    let mut mask = 0u8;

    if set & (1 << ShapeUpdate::Pos as u8) != 0 {
      mask |= SHAPE_F_POS;
    }
    if set & (1 << ShapeUpdate::Angle as u8) != 0 {
      mask |= SHAPE_F_ANGLE;
    }
    if set & (1 << ShapeUpdate::Health as u8) != 0 {
      mask |= SHAPE_F_HEALTH;
    }
    if set & (1 << ShapeUpdate::Static as u8) != 0 {
      mask |= SHAPE_F_STATIC;
    }

    mask
  }
}
