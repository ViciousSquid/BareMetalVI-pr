//! Samplers as the host describes them, from the console's sampler
//! description (`CreateSamplerX`), which names the hardware's sampler
//! fields. (Immediate samplers in shader code come decoded with the
//! translation.)

/// The fields both forms share. Platform neutral: the host D3D12 description ([`Fields::host`]) and
/// the native backend's (`crate::native`) are both made from it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Fields {
    /// Point 0, bilinear 1, anisotropic point 2, anisotropic bilinear 3.
    pub(crate) mag: u32,
    pub(crate) min: u32,
    /// None 0, point 1, linear 2.
    pub(crate) mip: u32,
    /// Plain 0, minimum 1, maximum 2.
    pub(crate) mode: u32,
    /// Host address modes.
    pub(crate) address: [u32; 3],
    pub(crate) anisotropy: u32,
    /// Host comparison function.
    pub(crate) compare: u32,
    pub(crate) min_lod: f32,
    pub(crate) max_lod: f32,
    pub(crate) bias: f32,
    pub(crate) border: [f32; 4],
}

/// The fields of a console sampler description.
pub(crate) fn console_fields(words: &[u32; 27]) -> Fields {
    let f = |i: usize| f32::from_bits(words[i]);
    Fields {
        mag: words[1],
        min: words[2],
        mip: words[3],
        mode: words[5],
        address: [words[6], words[7], words[8]],
        min_lod: f(9),
        max_lod: f(10),
        bias: f(11),
        anisotropy: words[13],
        compare: if (2..=8).contains(&words[16]) { words[16] } else { 0 },
        border: [f(17), f(18), f(19), f(20)],
    }
}

/// The fields of a standard 13-dword `D3D12_SAMPLER_DESC` (`CreateSampler`).
pub(crate) fn d3d12_fields(words: &[u32; 13]) -> Fields {
    let f = |i: usize| f32::from_bits(words[i]);
    let filter = words[0];
    let aniso = (filter & 0x40) != 0;
    let reduction = (filter >> 7) & 3;
    Fields {
        mag: if aniso { 3 } else { (filter >> 2) & 1 },
        min: if aniso { 3 } else { (filter >> 4) & 1 },
        mip: if aniso || (filter & 1) != 0 { 2 } else { 1 },
        mode: match reduction {
            2 => 1,
            3 => 2,
            _ => 0,
        },
        address: [words[1], words[2], words[3]],
        bias: f(4),
        anisotropy: words[5],
        compare: if reduction == 1 { words[6].clamp(1, 8) } else { 0 },
        border: [f(7), f(8), f(9), f(10)],
        min_lod: f(11),
        max_lod: f(12),
    }
}

