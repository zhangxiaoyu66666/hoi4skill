/// Minimal 64x64 texture header for tests that exercise resolution and header probing.
pub fn header() -> Vec<u8> {
    let mut header = vec![0u8; 128];
    header[..4].copy_from_slice(b"DDS ");
    header[4] = 124;
    header[12] = 64;
    header[16] = 64;
    header
}
