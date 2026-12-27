#![cfg(feature = "vulkan")]

use image::imageops::{resize, FilterType};
use librashader::presets::ShaderFeatures;
use librashader::runtime::Size;
use librashader_test::render::{vk::Vulkan, RenderTest};
use std::path::Path;

#[test]
#[ignore = "requires a Vulkan device"]
fn vulkan_renders_ubo_and_ubo_free_passes_at_requested_sizes() -> anyhow::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let input = root.join("../triangle.png");
    let original = image::open(&input)?.to_rgba8();
    let mut renderer = Vulkan::new(&input)?;

    for preset in [
        "vulkan-ubo.slangp",
        "vulkan-no-ubo.slangp",
        "vulkan-push-only.slangp",
        "vulkan-mixed.slangp",
    ] {
        let preset = root.join("tests/fixtures").join(preset);
        for size in [
            None,
            Some(Size {
                width: 321,
                height: 241,
            }),
            Some(Size {
                width: 1024,
                height: 768,
            }),
        ] {
            let output = renderer.render(&preset, ShaderFeatures::NONE, 0, size)?;
            let expected = match size {
                Some(size) => resize(&original, size.width, size.height, FilterType::Nearest),
                None => original.clone(),
            };
            assert_eq!(output.dimensions(), expected.dimensions(), "{preset:?}");
            for (x, y, pixel) in output.enumerate_pixels() {
                // Nearest sampling can choose either neighbor at an exact texel boundary.
                if (2 * x + 1) * original.width() % (2 * output.width()) == 0
                    || (2 * y + 1) * original.height() % (2 * output.height()) == 0
                {
                    continue;
                }
                assert_eq!(
                    pixel,
                    expected.get_pixel(x, y),
                    "{preset:?}, size {size:?}, pixel ({x}, {y})"
                );
            }
        }
    }

    Ok(())
}
