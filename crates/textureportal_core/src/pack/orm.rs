// Path: crates/textureportal_core/src/pack/orm.rs
// Description: Pack occlusion/roughness/metallic maps.

use crate::core::image::{FloatImage, RgbImage};
use crate::io::error::{Result, TexturePortalError};

pub fn pack_orm(
    ao: &FloatImage,
    roughness: &FloatImage,
    metallic: &FloatImage,
) -> Result<RgbImage> {
    if ao.width() != roughness.width()
        || ao.height() != roughness.height()
        || ao.width() != metallic.width()
        || ao.height() != metallic.height()
    {
        return Err(TexturePortalError::DimensionMismatch(
            "ORM inputs must match dimensions".into(),
        ));
    }

    Ok(RgbImage::from_fn(ao.width(), ao.height(), |x, y| {
        [ao.get(x, y), roughness.get(x, y), metallic.get(x, y)]
    }))
}
