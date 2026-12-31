#![allow(unused_assignments, unused_parens, clippy::all)]

pub(super) fn deobfuscate(key: &[u8; 16], file: &[u8; 20]) -> [u8; 16] {
    let mut r = [0u64; 32];
    let mut output = [0u8; 16];
    let mut block = 0x102f33e88u64;
    let mut zero = false;
    let mut carry = false;
    let mut negative = false;
    loop {
        match block {
            0x102f33e88 => {
                r[8] = (u32::from_le_bytes(key[0..4].try_into().unwrap())) as u64;
                r[9] = (u32::from_le_bytes(key[4..8].try_into().unwrap())) as u64;
                r[12] = (u32::from_le_bytes(key[8..12].try_into().unwrap())) as u64;
                r[10] = (u32::from_le_bytes(key[12..16].try_into().unwrap())) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(219u32)) as u64;
                r[20] = (4360458240u64) as u64;
                r[20] = ((r[20]).wrapping_add(1256u64)) as u64;
                r[11] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[8] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(314u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(13)) as u64;
                r[13] = ((r[10] as u32).rotate_right(3)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[9] as u32).rotate_right(25)) as u64;
                r[13] = (4294949490u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (25610u32) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[13] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[10] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(223u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[19] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[19] as u32).rotate_right(22)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[21] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[22] = ((r[10] as u32).wrapping_sub((r[21] as u32))) as u64;
                r[8] = (42920u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (41740u32 << 16)) as u64;
                r[23] = ((r[22] as u32)
                    .wrapping_mul((r[8] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[8] = (24484u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (5685u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (48381u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (53003u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[24] = ((r[19] as u32) ^ (r[0] as u32)) as u64;
                r[21] = ((r[21] as u32).wrapping_sub((r[24] as u32))) as u64;
                r[8] = (5437u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (4806u32 << 16)) as u64;
                r[0] = ((r[21] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[21]) as u64;
                r[2] = (r[24]) as u64;
                r[3] = (r[23]) as u64;
                r[4] = (7988u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (50010u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[22] = ((r[22] as u32).wrapping_add((r[0] as u32))) as u64;
                r[23] = ((r[23] as u32).wrapping_add((r[22] as u32))) as u64;
                r[8] = (14431u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (45971u32 << 16)) as u64;
                r[8] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[24] = ((r[8] as u32) ^ (r[24] as u32)) as u64;
                r[8] = (19619u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (6092u32 << 16)) as u64;
                r[0] = ((r[24] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[24]) as u64;
                r[2] = (r[23]) as u64;
                r[3] = (r[22]) as u64;
                r[4] = (17885u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (60207u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[19] = ((r[21] as u32).wrapping_add((r[0] as u32))) as u64;
                r[8] = (47052u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (36207u32 << 16)) as u64;
                r[21] = ((r[19] as u32)
                    .wrapping_mul((r[8] as u32))
                    .wrapping_add((r[22] as u32))) as u64;
                r[8] = ((r[21] as u32).rotate_right(9)) as u64;
                r[22] = ((r[23] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = (59213u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (32168u32 << 16)) as u64;
                r[23] = ((r[22] as u32)
                    .wrapping_mul((r[8] as u32))
                    .wrapping_add((r[24] as u32))) as u64;
                r[8] = (75u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (40720u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (64674u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (43431u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[24] = ((r[19] as u32) ^ (r[0] as u32)) as u64;
                r[21] = ((r[21] as u32) ^ (r[24] as u32)) as u64;
                r[8] = (60196u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (34825u32 << 16)) as u64;
                r[0] = ((r[21] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[21]) as u64;
                r[2] = (r[24]) as u64;
                r[3] = (r[23]) as u64;
                r[4] = (24282u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (40438u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[22] as u32).wrapping_add((r[0] as u32))) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(46u32)) as u64;
                r[9] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[23] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[9] as u32).rotate_right(18)) as u64;
                r[10] = ((r[24] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(461u32)) as u64;
                r[11] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[21] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = (1955u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (18949u32 << 16)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[8] as u32).rotate_right(9)) as u64;
                r[13] = ((r[11] as u32).rotate_right(13)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(29)) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(21)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(314u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(1)) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[9] as u32).rotate_right(3)) as u64;
                r[13] = ((r[8] as u32).rotate_right(14)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(361u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(6)) as u64;
                r[19] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[21] = ((r[19] as u32).wrapping_add((r[9] as u32))) as u64;
                r[22] = ((r[21] as u32) ^ (r[10] as u32)) as u64;
                r[23] = ((r[22] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = (28850u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (36588u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (3637u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (44371u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32).wrapping_add((r[0] as u32))) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(394u32)) as u64;
                r[9] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[11] = ((r[21] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = (10080u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (40332u32 << 16)) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32) ^ (r[22] as u32)) as u64;
                r[9] = ((r[12] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(443u32)) as u64;
                r[9] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[10] = ((r[23] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[8] = (16806u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (12745u32 << 16)) as u64;
                r[8] = ((r[9] as u32).wrapping_mul((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[8] as u32).rotate_right(8)) as u64;
                r[13] = ((r[9] as u32).rotate_right(17)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[21] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                block = if ((r[21] as u32) & (1 << 6)) == 0 {
                    0x102f34240
                } else {
                    0x102f34178
                };
                continue;
            }
            0x102f34178 => {
                r[11] = ((r[8] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(509u32)) as u64;
                r[11] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[9] as u32).rotate_right(24)) as u64;
                r[12] = ((r[10] as u32).rotate_right(28)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = (11380u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (44588u32 << 16)) as u64;
                r[11] = ((r[10] as u32).wrapping_mul((r[11] as u32))) as u64;
                r[19] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[19] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(500u32)) as u64;
                r[9] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[22] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[8] = ((r[22] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(44u32)) as u64;
                r[8] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[23] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = (2792u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (13422u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (16339u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (41877u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32).wrapping_add((r[0] as u32))) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(296u32)) as u64;
                r[9] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[22] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[23] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[10] as u32).rotate_right(23)) as u64;
                r[11] = ((r[11] as u32).wrapping_add(3305u32)) as u64;
                r[12] = (19707u32) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[8] as u32).rotate_right(25)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[9] as u32).rotate_right(9)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[21] as u32)) as u64;
                block = 0x102f34240;
            }
            0x102f34240 => {
                r[10] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(240u32)) as u64;
                r[11] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[19] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[21] = ((r[19] as u32).wrapping_add((r[21] as u32))) as u64;
                r[9] = (27673u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (35016u32 << 16)) as u64;
                r[9] = ((r[21] as u32).wrapping_mul((r[9] as u32))) as u64;
                r[22] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[23] = ((r[22] as u32) ^ (r[10] as u32)) as u64;
                r[8] = (50649u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (9909u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (20471u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (36344u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32).wrapping_add((r[0] as u32))) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(311u32)) as u64;
                r[9] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[21] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[22] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[23] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(28)) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[9] as u32).rotate_right(28)) as u64;
                r[13] = ((r[8] as u32).rotate_right(25)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[8] as u32).rotate_right(5)) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(6)) as u64;
                r[13] = ((r[8] as u32).rotate_right(10)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[12] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(281u32)) as u64;
                r[10] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[8] = (49689u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (19841u32 << 16)) as u64;
                r[8] = ((r[10] as u32).wrapping_mul((r[8] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                block = if ((r[8] as u32) & (1 << 4)) == 0 {
                    0x102f343c8
                } else {
                    0x102f3431c
                };
                continue;
            }
            0x102f3431c => {
                r[12] = ((r[9] as u32).rotate_right(23)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[10] as u32).wrapping_neg()) as u64;
                r[11] = ((r[11] as u32).rotate_right(21)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (52244u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (12225u32 << 16)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = (44684u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (56773u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (28935u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (6038u32 << 16)) as u64;
                r[12] = ((r[10] as u32).wrapping_mul((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(14)) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[9] as u32).rotate_right(31)) as u64;
                r[11] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[12] = (65090u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (55266u32 << 16)) as u64;
                r[9] = ((r[11] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[12] = (37939u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (61232u32 << 16)) as u64;
                r[12] = ((r[9] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[12] as u32).rotate_right(8)) as u64;
                r[13] = (23840u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294962772u32) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(139u32)) as u64;
                r[11] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                block = 0x102f343c8;
            }
            0x102f343c8 => {
                block = if ((r[9] as u32) & (1 << 5)) == 0 {
                    0x102f3442c
                } else {
                    0x102f343cc
                };
                continue;
            }
            0x102f343cc => {
                r[12] = ((r[8] as u32).rotate_right(5)) as u64;
                r[13] = ((r[10] as u32).rotate_right(22)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32).rotate_right(26)) as u64;
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[8] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(391u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[10] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(173u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[8] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(187u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32).rotate_right(16)) as u64;
                r[8] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f3442c;
            }
            0x102f3442c => {
                r[12] = ((r[9] as u32).rotate_right(9)) as u64;
                r[13] = ((r[10] as u32).rotate_right(19)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[14] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                zero = ((r[8] as u32) & 65536u32) == 0;
                r[11] = (if zero { (r[11] as u32) } else { (r[12] as u32) }) as u64;
                r[10] = (if zero { (r[10] as u32) } else { (r[13] as u32) }) as u64;
                r[9] = (if zero { (r[9] as u32) } else { (r[14] as u32) }) as u64;
                r[12] = (12068u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (14231u32 << 16)) as u64;
                r[11] = ((r[9] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(329u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(7)) as u64;
                r[13] = (4294939102u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (15851u32) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[9] as u32).rotate_right(24)) as u64;
                r[13] = (23430u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[8] as u32).wrapping_sub(1650u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[12] as u32).rotate_right(7)) as u64;
                r[13] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[13] as u32).rotate_right(25)) as u64;
                r[9] = ((r[10] as u32).rotate_right(4)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[11] = ((r[8] as u32).rotate_right(25)) as u64;
                r[11] = ((r[11] as u32).wrapping_add(849u32)) as u64;
                r[12] = (15158u32) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[13] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = (4294967288u32) as u64;
                r[12] = ((r[12] as u32) | !((r[11] as u32) >> 23)) as u64;
                r[13] = (42290u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (1335u32 << 16)) as u64;
                block = 0x102f344f0;
            }
            0x102f344f0 => {
                r[10] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                carry = (r[12] as u32).overflowing_add(1u32).1;
                r[12] = ((r[12] as u32).wrapping_add(1u32)) as u64;
                zero = (r[12] as u32) == 0;
                negative = ((r[12] as u32) >> 31) != 0;
                block = if !carry { 0x102f344f0 } else { 0x102f3450c };
                continue;
            }
            0x102f3450c => {
                r[10] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[12] = (51014u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (24956u32 << 16)) as u64;
                r[12] = ((r[10] as u32).wrapping_mul((r[12] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(4u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[10] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(18u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(16)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(312u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[19] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[19] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(326u32)) as u64;
                r[10] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[21] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[21] as u32).rotate_right(25)) as u64;
                r[22] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[23] = ((r[22] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = (64920u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (62136u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (63592u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (51463u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(485u32)) as u64;
                r[9] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[21] as u32)) as u64;
                r[10] = ((r[22] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(359u32)) as u64;
                r[10] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[19] = ((r[23] as u32) ^ (r[10] as u32)) as u64;
                r[21] = ((r[8] as u32).wrapping_sub((r[19] as u32))) as u64;
                r[8] = ((r[21] as u32).rotate_right(6)) as u64;
                r[23] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[22] = ((r[22] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = (26175u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (25356u32 << 16)) as u64;
                r[0] = ((r[22] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[22]) as u64;
                r[2] = (r[23]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (10546u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (39606u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[10] = ((r[19] as u32).wrapping_add((r[0] as u32))) as u64;
                r[9] = ((r[21] as u32) ^ (r[10] as u32)) as u64;
                r[8] = ((r[23] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[8] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(444u32)) as u64;
                r[11] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[28] = ((r[22] as u32) ^ (r[11] as u32)) as u64;
                r[21] = ((r[10] as u32) ^ (r[28] as u32).rotate_right(15)) as u64;
                r[10] = (((r[21] as u32) >> 20) & 7u32) as u64;
                r[19] = ((r[10] as u32).wrapping_add(1u32)) as u64;
                r[24] = (40990u32) as u64;
                r[24] = (((r[24] as u32) & 65535u32) | (62615u32 << 16)) as u64;
                r[25] = (11224u32) as u64;
                r[25] = (((r[25] as u32) & 65535u32) | (19837u32 << 16)) as u64;
                r[26] = (42544u32) as u64;
                r[26] = (((r[26] as u32) & 65535u32) | (56197u32 << 16)) as u64;
                r[27] = (20552u32) as u64;
                r[27] = (((r[27] as u32) & 65535u32) | (14337u32 << 16)) as u64;
                r[20] = (57308u32) as u64;
                r[20] = (((r[20] as u32) & 65535u32) | (13560u32 << 16)) as u64;
                block = 0x102f34650;
            }
            0x102f34650 => {
                r[10] = ((r[28] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(170u32)) as u64;
                r[11] = (4360458240u64) as u64;
                r[11] = ((r[11]).wrapping_add(1256u64)) as u64;
                r[10] =
                    (TABLE[((r[11] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[22] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[23] = ((r[22] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = (10832u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (45089u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (52734u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (47857u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[28] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[9] = ((r[8] as u32)
                    .wrapping_mul((r[24] as u32))
                    .wrapping_add((r[22] as u32))) as u64;
                r[28] = ((r[9] as u32) ^ (r[23] as u32)) as u64;
                r[22] = ((r[28] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[22] as u32).wrapping_mul((r[25] as u32))) as u64;
                r[23] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[26] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (14678u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (34073u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[28] as u32).wrapping_add((r[0] as u32))) as u64;
                r[9] = ((r[22] as u32) ^ (r[8] as u32).rotate_right(1)) as u64;
                r[10] = ((r[23] as u32) ^ (r[9] as u32).rotate_right(19)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[27] as u32))) as u64;
                r[11] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[9] as u32).wrapping_add((r[20] as u32))) as u64;
                r[10] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[8] = ((r[11] as u32) ^ (r[10] as u32).rotate_right(9)) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[28] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[21] as u32)) as u64;
                carry = (r[19] as u32) >= 1u32;
                r[19] = ((r[19] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[19] as u32) == 0;
                negative = ((r[19] as u32) >> 31) != 0;
                block = if !zero { 0x102f34650 } else { 0x102f346fc };
                continue;
            }
            0x102f346fc => {
                r[10] = ((r[28] as u32).rotate_right(13)) as u64;
                r[11] = (4294934857u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (4294952159u32) as u64;
                r[11] = ((r[21] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[9] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(165u32)) as u64;
                r[20] = (4360458240u64) as u64;
                r[20] = ((r[20]).wrapping_add(1256u64)) as u64;
                r[10] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[8] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[8] as u32) ^ (r[21] as u32)) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[28] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = (16420u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (19870u32 << 16)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[8] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(392u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[19] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = (61440u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (8027u32 << 16)) as u64;
                r[11] = ((r[19] as u32).wrapping_add((r[11] as u32))) as u64;
                r[21] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[22] = ((r[21] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[22] as u32).rotate_right(15)) as u64;
                r[9] = ((r[21] as u32).rotate_right(15)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[23] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = (1537u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (50048u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (43429u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (46702u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32).wrapping_add((r[0] as u32))) as u64;
                r[15] = ((r[21] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[15] as u32).rotate_right(3)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub(3025u32)) as u64;
                r[10] = (27306u32) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[14] = ((r[22] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[14] as u32).wrapping_add((r[23] as u32))) as u64;
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[8] as u32) & 7u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(1u32)) as u64;
                r[11] = (19950u32) as u64;
                r[12] = (4294961097u32) as u64;
                r[13] = (2997u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (52887u32 << 16)) as u64;
                r[28] = (r[20]) as u64;
                block = 0x102f347f0;
            }
            0x102f347f0 => {
                r[16] = ((r[10] as u32).rotate_right(11)) as u64;
                r[17] = ((r[14] as u32).rotate_right(15)) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[16] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[17] as u32))) as u64;
                r[14] = ((r[15] as u32) ^ (r[14] as u32)) as u64;
                r[16] = ((r[14] as u32).rotate_right(10)) as u64;
                r[17] = ((r[15] as u32).rotate_right(17)) as u64;
                r[10] = ((r[17] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[16] as u32))) as u64;
                r[15] = ((r[10] as u32).wrapping_add((r[15] as u32))) as u64;
                r[16] = ((r[15] as u32).rotate_right(6)) as u64;
                r[17] = ((r[10] as u32).rotate_right(16)) as u64;
                r[14] = ((r[17] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[16] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[14] as u32).rotate_right(27)) as u64;
                r[16] = ((r[10] as u32).rotate_right(26)) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[11] as u32))) as u64;
                r[17] = ((r[14] as u32).wrapping_add((r[12] as u32))) as u64;
                r[15] = ((r[17] as u32) ^ (r[15] as u32)) as u64;
                r[15] = ((r[15] as u32) ^ (r[16] as u32)) as u64;
                r[16] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = ((r[16] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[16] as u32)) as u64;
                r[15] = ((r[15] as u32) ^ (r[8] as u32)) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                negative = ((r[9] as u32) >> 31) != 0;
                block = if !zero { 0x102f347f0 } else { 0x102f34858 };
                continue;
            }
            0x102f34858 => {
                r[9] = ((r[15] as u32) ^ (r[10] as u32).rotate_right(4)) as u64;
                r[11] = ((r[9] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(25)) as u64;
                r[13] = (17417u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294944015u32) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[13] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(10)) as u64;
                r[13] = ((r[8] as u32).rotate_right(12)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(21)) as u64;
                r[13] = (11465u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294936259u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[19] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[21] = ((r[19] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[21] as u32).rotate_right(1)) as u64;
                r[11] = ((r[19] as u32).rotate_right(18)) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[22] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[23] = ((r[9] as u32).wrapping_sub((r[22] as u32))) as u64;
                r[8] = (59637u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (49163u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (8860u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (4142u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[0] as u32) ^ (r[19] as u32)) as u64;
                r[10] = ((r[21] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[22] as u32))) as u64;
                r[9] = ((r[11] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(41u32)) as u64;
                r[9] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[23] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = (39916u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (34561u32 << 16)) as u64;
                r[22] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[22] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(447u32)) as u64;
                r[10] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[21] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[21] as u32) >> 30) as u64;
                r[19] = ((r[10] as u32).wrapping_add(1u32)) as u64;
                r[20] = (35351u32) as u64;
                r[20] = (((r[20] as u32) & 65535u32) | (21135u32 << 16)) as u64;
                r[24] = (61588u32) as u64;
                r[24] = (((r[24] as u32) & 65535u32) | (24741u32 << 16)) as u64;
                block = 0x102f34940;
            }
            0x102f34940 => {
                r[25] = ((r[9] as u32).wrapping_sub((r[22] as u32))) as u64;
                r[23] = ((r[25] as u32)
                    .wrapping_mul((r[20] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[23] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(132u32)) as u64;
                r[8] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[22] = ((r[8] as u32).wrapping_add((r[22] as u32))) as u64;
                r[0] = ((r[22] as u32).wrapping_add((r[24] as u32))) as u64;
                r[1] = (r[22]) as u64;
                r[2] = (r[23]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (37477u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (22468u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[0] as u32).wrapping_add((r[25] as u32))) as u64;
                r[10] = ((r[8] as u32) ^ (r[23] as u32)) as u64;
                r[11] = ((r[10] as u32) ^ (r[22] as u32)) as u64;
                r[25] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[25] as u32) ^ (r[21] as u32)) as u64;
                r[8] = ((r[25] as u32).rotate_right(30)) as u64;
                r[8] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[22] = ((r[11] as u32) ^ (r[8] as u32).rotate_right(9)) as u64;
                carry = (r[19] as u32) >= 1u32;
                r[19] = ((r[19] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[19] as u32) == 0;
                negative = ((r[19] as u32) >> 31) != 0;
                block = if !zero { 0x102f34940 } else { 0x102f3499c };
                continue;
            }
            0x102f3499c => {
                block = if ((r[22] as u32) & (1 << 16)) != 0 {
                    0x102f373d0
                } else {
                    0x102f349a0
                };
                continue;
            }
            0x102f349a0 => {
                block = if ((r[21] as u32) & (1 << 6)) != 0 {
                    0x102f37490
                } else {
                    0x102f349a4
                };
                continue;
            }
            0x102f349a4 => {
                block = if ((r[22] as u32) & (1 << 14)) != 0 {
                    0x102f37548
                } else {
                    0x102f349a8
                };
                continue;
            }
            0x102f349a8 => {
                block = if ((r[21] as u32) & (1 << 4)) == 0 {
                    0x102f34a3c
                } else {
                    0x102f349ac
                };
                continue;
            }
            0x102f349ac => {
                r[9] = ((r[9] as u32).wrapping_sub((r[22] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[9] as u32).rotate_right(7)) as u64;
                r[10] = ((r[22] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(3)) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[9] as u32).rotate_right(18)) as u64;
                r[12] = (7214u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (16136u32) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[8] as u32).rotate_right(30)) as u64;
                r[11] = ((r[10] as u32).rotate_right(6)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = (30999u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (15496u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = (22213u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (22141u32 << 16)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[8] as u32).rotate_right(8)) as u64;
                r[12] = (4294939412u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (4294960339u32) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[22] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[21] as u32)) as u64;
                block = 0x102f34a3c;
            }
            0x102f34a3c => {
                r[10] = (64876u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (47479u32 << 16)) as u64;
                r[9] = ((r[22] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[9] as u32).rotate_right(2)) as u64;
                r[11] = ((r[22] as u32).rotate_right(2)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[10] = ((r[8] as u32).rotate_right(23)) as u64;
                r[10] = ((r[21] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[22] as u32))) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(56u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(31)) as u64;
                r[13] = (4294961363u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (25073u32) as u64;
                r[13] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(56u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[10] as u32).rotate_right(26)) as u64;
                r[13] = (4294953902u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[8] as u32).wrapping_add(235u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(25)) as u64;
                r[13] = ((r[11] as u32).rotate_right(2)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[8] as u32).rotate_right(14)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(24)) as u64;
                r[13] = ((r[8] as u32).rotate_right(4)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[12] = (10169u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (36516u32 << 16)) as u64;
                r[12] = ((r[9] as u32).wrapping_mul((r[12] as u32))) as u64;
                r[8] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[8] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(356u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[10] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(377u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[19] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[21] = ((r[9] as u32).wrapping_add((r[19] as u32))) as u64;
                r[9] = ((r[21] as u32).rotate_right(10)) as u64;
                r[22] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[23] = ((r[10] as u32).wrapping_sub((r[22] as u32))) as u64;
                r[8] = (59506u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (23955u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (19360u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (57835u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32) ^ (r[0] as u32)) as u64;
                r[9] = ((r[21] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = (38786u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (54842u32 << 16)) as u64;
                r[10] = ((r[9] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[22] as u32))) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(301u32)) as u64;
                r[11] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[23] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[8] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[8] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(198u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[12] as u32).rotate_right(15)) as u64;
                r[13] = ((r[9] as u32).rotate_right(9)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[11] as u32).rotate_right(4)) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = (58424u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (44032u32 << 16)) as u64;
                r[12] = ((r[11] as u32).wrapping_mul((r[12] as u32))) as u64;
                r[8] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(3)) as u64;
                r[13] = (4294953362u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294954578u32) as u64;
                r[13] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[10] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(498u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[8] = ((r[12] as u32).rotate_right(23)) as u64;
                r[8] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = (53799u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (3891u32 << 16)) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = (44231u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (51412u32 << 16)) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[10] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(71u32)) as u64;
                r[8] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[13] = ((r[8] as u32).rotate_right(27)) as u64;
                r[9] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = (54128u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (61609u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[11] as u32) >> 31) as u64;
                r[12] = ((r[12] as u32).wrapping_add(1u32)) as u64;
                r[13] = (4294953145u32) as u64;
                r[14] = (14279u32) as u64;
                r[15] = (5732u32) as u64;
                r[15] = (((r[15] as u32) & 65535u32) | (11991u32 << 16)) as u64;
                block = 0x102f34c6c;
            }
            0x102f34c6c => {
                r[16] = ((r[9] as u32).rotate_right(21)) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[13] as u32))) as u64;
                r[17] = ((r[8] as u32).wrapping_add((r[14] as u32))) as u64;
                r[16] = ((r[16] as u32) ^ (r[17] as u32)) as u64;
                r[10] = ((r[16] as u32).wrapping_add((r[10] as u32))) as u64;
                r[16] = ((r[10] as u32).rotate_right(18)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[9] = ((r[8] as u32)
                    .wrapping_mul((r[15] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                carry = (r[12] as u32) >= 1u32;
                r[12] = ((r[12] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[12] as u32) == 0;
                negative = ((r[12] as u32) >> 31) != 0;
                block = if !zero { 0x102f34c6c } else { 0x102f34c98 };
                continue;
            }
            0x102f34c98 => {
                r[12] = ((r[9] as u32).rotate_right(5)) as u64;
                r[13] = ((r[11] as u32).rotate_right(19)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(4)) as u64;
                r[14] = ((r[10] as u32).rotate_right(21)) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(6)) as u64;
                r[14] = (4294942273u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (9012u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[8] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(187u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[19] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[21] = ((r[9] as u32).wrapping_sub((r[19] as u32))) as u64;
                r[22] = ((r[21] as u32) ^ (r[10] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[22] as u32))) as u64;
                r[9] = (23759u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (40471u32 << 16)) as u64;
                r[23] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = (48291u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (59443u32 << 16)) as u64;
                r[0] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (45231u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (39300u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[24] = ((r[19] as u32) ^ (r[0] as u32)) as u64;
                r[21] = ((r[21] as u32) ^ (r[24] as u32).rotate_right(17)) as u64;
                r[8] = (58179u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (17256u32 << 16)) as u64;
                r[0] = ((r[21] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[21]) as u64;
                r[2] = (r[24]) as u64;
                r[3] = (r[23]) as u64;
                r[4] = (6846u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (33334u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[22] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(19u32)) as u64;
                r[9] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[23] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = (11282u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (32268u32 << 16)) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[24] as u32)) as u64;
                r[11] = ((r[10] as u32).rotate_right(28)) as u64;
                r[12] = ((r[9] as u32).rotate_right(7)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[21] as u32)) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = (9864u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (6458u32 << 16)) as u64;
                r[10] = ((r[12] as u32)
                    .wrapping_mul((r[9] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[9] = ((r[11] as u32).rotate_right(2)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[8] as u32).rotate_right(4)) as u64;
                r[13] = ((r[9] as u32).rotate_right(26)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[21] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[21] as u32).rotate_right(25)) as u64;
                r[22] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = (4294967288u32) as u64;
                r[10] = ((r[10] as u32) | !((r[22] as u32) >> 26)) as u64;
                r[11] = (13745u32) as u64;
                r[12] = (52357u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (7259u32 << 16)) as u64;
                block = 0x102f34dd8;
            }
            0x102f34dd8 => {
                r[9] = ((r[9] as u32).wrapping_add((r[21] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(31)) as u64;
                r[14] = ((r[21] as u32).rotate_right(30)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[8] = ((r[13] as u32) ^ (r[8] as u32)) as u64;
                r[13] = ((r[8] as u32).rotate_right(1)) as u64;
                r[13] = ((r[13] as u32).wrapping_sub(3945u32)) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[13] = ((r[21] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[14] = ((r[13] as u32).rotate_right(28)) as u64;
                r[9] = ((r[14] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[14] = ((r[8] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(46u32)) as u64;
                r[14] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[21] = ((r[13] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[22] as u32)) as u64;
                carry = (r[10] as u32).overflowing_add(1u32).1;
                r[10] = ((r[10] as u32).wrapping_add(1u32)) as u64;
                zero = (r[10] as u32) == 0;
                negative = ((r[10] as u32) >> 31) != 0;
                block = if !carry { 0x102f34dd8 } else { 0x102f34e38 };
                continue;
            }
            0x102f34e38 => {
                r[10] = (4294967288u32) as u64;
                r[24] = (31603u32) as u64;
                r[24] = (((r[24] as u32) & 65535u32) | (58992u32 << 16)) as u64;
                r[25] = (50206u32) as u64;
                r[25] = (((r[25] as u32) & 65535u32) | (53350u32 << 16)) as u64;
                r[26] = (7717u32) as u64;
                r[27] = (4294961628u32) as u64;
                r[20] = (r[28]) as u64;
                r[28] = ((r[10] as u32) | !((r[21] as u32) >> 17)) as u64;
                block = 0x102f34e5c;
            }
            0x102f34e5c => {
                r[10] = ((r[22] as u32).rotate_right(25)) as u64;
                r[11] = (21519u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (4294941448u32) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = ((r[22] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(251u32)) as u64;
                r[11] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[8] as u32).rotate_right(26)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[19] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[22] = ((r[19] as u32)
                    .wrapping_mul((r[24] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[22] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(242u32)) as u64;
                r[8] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[23] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[25] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (62207u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (1726u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[9] = ((r[22] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = ((r[9] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(39u32)) as u64;
                r[10] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[23] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(94u32)) as u64;
                r[11] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[8] = ((r[11] as u32).rotate_right(24)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[26] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[27] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[22] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[21] as u32)) as u64;
                carry = (r[28] as u32).overflowing_add(1u32).1;
                r[28] = ((r[28] as u32).wrapping_add(1u32)) as u64;
                zero = (r[28] as u32) == 0;
                negative = ((r[28] as u32) >> 31) != 0;
                block = if !carry { 0x102f34e5c } else { 0x102f34f20 };
                continue;
            }
            0x102f34f20 => {
                r[10] = (4294967288u32) as u64;
                r[10] = ((r[10] as u32) | !((r[22] as u32) >> 24)) as u64;
                r[11] = (56173u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (36201u32 << 16)) as u64;
                block = 0x102f34f30;
            }
            0x102f34f30 => {
                r[12] = ((r[21] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(291u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[8] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[21] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(30)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[8] as u32).rotate_right(30)) as u64;
                r[14] = ((r[9] as u32).rotate_right(29)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(15)) as u64;
                r[14] = ((r[8] as u32).rotate_right(21)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(78u32)) as u64;
                r[13] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[21] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[22] as u32)) as u64;
                carry = (r[10] as u32).overflowing_add(1u32).1;
                r[10] = ((r[10] as u32).wrapping_add(1u32)) as u64;
                zero = (r[10] as u32) == 0;
                negative = ((r[10] as u32) >> 31) != 0;
                block = if !carry { 0x102f34f30 } else { 0x102f34f98 };
                continue;
            }
            0x102f34f98 => {
                block = if ((r[21] as u32) & (1 << 25)) == 0 {
                    0x102f34fbc
                } else {
                    0x102f34f9c
                };
                continue;
            }
            0x102f34f9c => {
                r[10] = ((r[22] as u32).rotate_right(1)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = (20669u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (24673u32 << 16)) as u64;
                r[10] = ((r[8] as u32).wrapping_mul((r[10] as u32))) as u64;
                r[22] = ((r[10] as u32) ^ (r[22] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[21] as u32)) as u64;
                block = 0x102f34fbc;
            }
            0x102f34fbc => {
                r[10] = ((r[22] as u32).rotate_right(29)) as u64;
                r[23] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[24] = ((r[23] as u32) ^ (r[8] as u32)) as u64;
                r[8] = (32049u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (54892u32 << 16)) as u64;
                r[0] = ((r[24] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[24]) as u64;
                r[2] = (r[23]) as u64;
                r[3] = (r[22]) as u64;
                r[4] = (32526u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (16167u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[21] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[22] as u32))) as u64;
                r[10] = ((r[9] as u32).rotate_right(26)) as u64;
                r[11] = (4294957957u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (10445u32) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[23] as u32))) as u64;
                r[11] = ((r[24] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(6)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[8] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(386u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[14] = (63778u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (45594u32 << 16)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[13] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                zero = ((r[9] as u32) & 8388608u32) == 0;
                r[10] = (if zero { (r[10] as u32) } else { (r[12] as u32) }) as u64;
                r[8] = (if zero { (r[8] as u32) } else { (r[14] as u32) }) as u64;
                r[12] = ((r[8] as u32).rotate_right(7)) as u64;
                r[11] = (if zero { (r[11] as u32) } else { (r[13] as u32) }) as u64;
                r[13] = (17931u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294950329u32) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(10)) as u64;
                r[13] = ((r[10] as u32).rotate_right(14)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(19)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[19] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[19] as u32).rotate_right(19)) as u64;
                r[13] = ((r[11] as u32).rotate_right(11)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[21] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[22] = ((r[21] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[22] as u32).rotate_right(27)) as u64;
                r[9] = ((r[21] as u32).rotate_right(2)) as u64;
                r[9] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[23] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = (27834u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (20362u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (39109u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (44847u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[19] = ((r[19] as u32) ^ (r[0] as u32)) as u64;
                r[8] = ((r[19] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(25u32)) as u64;
                r[8] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[21] = ((r[21] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[21] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(163u32)) as u64;
                r[8] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[22] = ((r[22] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[23] = ((r[23] as u32).wrapping_add((r[22] as u32))) as u64;
                r[8] = (482u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (26897u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (54265u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (3165u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[9] = ((r[21] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = (57382u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (65363u32 << 16)) as u64;
                r[10] = ((r[9] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[22] as u32))) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(389u32)) as u64;
                r[11] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[23] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[13] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[8] = ((r[13] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(167u32)) as u64;
                r[8] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[8] as u32).rotate_right(15)) as u64;
                r[11] = ((r[10] as u32).rotate_right(25)) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[21] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                block = if ((r[21] as u32) & (1 << 20)) == 0 {
                    0x102f352bc
                } else {
                    0x102f35188
                };
                continue;
            }
            0x102f35188 => {
                r[11] = ((r[9] as u32).rotate_right(22)) as u64;
                r[12] = ((r[8] as u32).rotate_right(7)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[19] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[19] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(455u32)) as u64;
                r[10] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[22] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[23] = ((r[22] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = (25131u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (33833u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (43241u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (39314u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[19] = ((r[0] as u32) ^ (r[19] as u32)) as u64;
                r[2] = ((r[22] as u32).wrapping_sub((r[19] as u32))) as u64;
                r[8] = ((r[2] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(60u32)) as u64;
                r[8] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[23] = ((r[23] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = (30034u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (21012u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (58397u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (63168u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[9] = ((r[22] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[10] = ((r[23] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = (64840u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (59129u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(23)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[8] as u32).rotate_right(1)) as u64;
                r[12] = ((r[10] as u32).rotate_right(30)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[9] as u32).rotate_right(12)) as u64;
                r[12] = (4294941752u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (4294954504u32) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[19] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[19] as u32).rotate_right(24)) as u64;
                r[11] = (21797u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (27517u32) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[22] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = (6421u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (8837u32 << 16)) as u64;
                r[9] = ((r[22] as u32).wrapping_mul((r[9] as u32))) as u64;
                r[23] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[8] = (14847u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (14888u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (11882u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (20100u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[9] = ((r[22] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[23] as u32) ^ (r[21] as u32)) as u64;
                block = 0x102f352bc;
            }
            0x102f352bc => {
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(273u32)) as u64;
                r[11] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[21] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[19] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[19] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(69u32)) as u64;
                r[10] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[21] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[22] = ((r[11] as u32) ^ (r[21] as u32).rotate_right(29)) as u64;
                r[23] = ((r[22] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = (58816u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (63962u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (18278u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (331u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[24] = ((r[19] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[21] = ((r[24] as u32).wrapping_add((r[21] as u32))) as u64;
                r[25] = ((r[21] as u32) ^ (r[22] as u32)) as u64;
                r[8] = (27430u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (17820u32 << 16)) as u64;
                r[0] = ((r[25] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[25]) as u64;
                r[2] = (r[21]) as u64;
                r[3] = (r[24]) as u64;
                r[4] = (28175u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (10528u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[19] = ((r[23] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[23] = ((r[19] as u32) ^ (r[24] as u32)) as u64;
                r[8] = (65522u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (31127u32 << 16)) as u64;
                r[8] = ((r[23] as u32).wrapping_mul((r[8] as u32))) as u64;
                r[22] = ((r[8] as u32) ^ (r[21] as u32)) as u64;
                r[21] = ((r[25] as u32).wrapping_sub((r[22] as u32))) as u64;
                r[8] = (64525u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (17969u32 << 16)) as u64;
                r[0] = ((r[21] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[21]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[23]) as u64;
                r[4] = (43331u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (34382u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32).wrapping_add((r[0] as u32))) as u64;
                block = if ((r[8] as u32) & (1 << 28)) == 0 {
                    0x102f353cc
                } else {
                    0x102f35390
                };
                continue;
            }
            0x102f35390 => {
                r[9] = ((r[21] as u32).rotate_right(12)) as u64;
                r[10] = ((r[22] as u32).rotate_right(24)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[23] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[9] as u32).rotate_right(30)) as u64;
                r[10] = ((r[22] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(3)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[21] as u32))) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(225u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[22] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[21] = ((r[22] as u32) ^ (r[11] as u32)) as u64;
                r[23] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                block = 0x102f353cc;
            }
            0x102f353cc => {
                r[9] = (((r[21] as u32) >> 6) & 7u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(1u32)) as u64;
                r[10] = (61733u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (5466u32 << 16)) as u64;
                r[11] = (4294953954u32) as u64;
                r[12] = (4294943674u32) as u64;
                block = 0x102f353e4;
            }
            0x102f353e4 => {
                r[13] = ((r[23] as u32).wrapping_sub((r[22] as u32))) as u64;
                r[14] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[13] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[14] = ((r[13] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(134u32)) as u64;
                r[14] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[22] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[14] as u32)) as u64;
                r[14] = ((r[8] as u32) ^ (r[23] as u32)) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[15] = ((r[13] as u32).rotate_right(17)) as u64;
                r[16] = ((r[14] as u32).rotate_right(19)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[22] = ((r[8] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[8] = ((r[22] as u32).rotate_right(28)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[15] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[15] as u32)) as u64;
                r[8] = ((r[14] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[23] = ((r[13] as u32) ^ (r[21] as u32)) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                negative = ((r[9] as u32) >> 31) != 0;
                block = if !zero { 0x102f353e4 } else { 0x102f35444 };
                continue;
            }
            0x102f35444 => {
                r[9] = ((r[8] as u32).wrapping_add((r[23] as u32))) as u64;
                r[10] = ((r[9] as u32).rotate_right(13)) as u64;
                r[11] = ((r[8] as u32).rotate_right(19)) as u64;
                r[11] = ((r[22] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[21] as u32) ^ (r[10] as u32).rotate_right(2)) as u64;
                r[12] = ((r[11] as u32).rotate_right(12)) as u64;
                r[13] = ((r[10] as u32).rotate_right(21)) as u64;
                r[8] = ((r[13] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[8] as u32).rotate_right(19)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(31)) as u64;
                r[13] = (30314u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294943478u32) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(19)) as u64;
                r[13] = (8609u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (8409u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[19] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = (29838u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (29490u32 << 16)) as u64;
                r[21] = ((r[19] as u32)
                    .wrapping_mul((r[9] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[21] as u32).wrapping_add((r[19] as u32))) as u64;
                r[22] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[23] = ((r[8] as u32).wrapping_sub((r[22] as u32))) as u64;
                r[8] = (18504u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (56810u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (60442u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (37760u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(367u32)) as u64;
                r[9] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[19] = ((r[9] as u32).wrapping_add((r[21] as u32))) as u64;
                r[21] = ((r[19] as u32) ^ (r[22] as u32)) as u64;
                r[9] = ((r[21] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(240u32)) as u64;
                r[9] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[22] = ((r[9] as u32).wrapping_add((r[23] as u32))) as u64;
                r[23] = ((r[22] as u32) ^ (r[8] as u32)) as u64;
                r[8] = (23837u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (49369u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (31953u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (41991u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[0] as u32).wrapping_add((r[19] as u32))) as u64;
                r[9] = ((r[8] as u32).rotate_right(26)) as u64;
                r[10] = ((r[23] as u32).rotate_right(9)) as u64;
                r[10] = ((r[21] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[9] as u32) ^ (r[22] as u32)) as u64;
                r[11] = ((r[10] as u32).rotate_right(28)) as u64;
                r[12] = (28807u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (27183u32) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[23] as u32))) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[8] as u32).rotate_right(26)) as u64;
                r[13] = (21829u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (16880u32) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(6)) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[19] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[21] = ((r[8] as u32) ^ (r[19] as u32).rotate_right(14)) as u64;
                r[22] = ((r[21] as u32).wrapping_add((r[9] as u32))) as u64;
                r[23] = ((r[22] as u32) ^ (r[10] as u32)) as u64;
                r[8] = (53738u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (20807u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (54728u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (29527u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[24] = ((r[19] as u32).wrapping_add((r[0] as u32))) as u64;
                r[8] = (36764u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (40882u32 << 16)) as u64;
                r[0] = ((r[24] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[24]) as u64;
                r[2] = (r[23]) as u64;
                r[3] = (r[22]) as u64;
                r[4] = (29083u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (18546u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[21] = ((r[21] as u32).wrapping_add((r[0] as u32))) as u64;
                r[22] = ((r[22] as u32) ^ (r[21] as u32)) as u64;
                r[23] = ((r[23] as u32).wrapping_sub((r[22] as u32))) as u64;
                r[8] = (3277u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (52306u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (33215u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (13013u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[24] as u32).wrapping_add((r[0] as u32))) as u64;
                r[19] = ((r[21] as u32) ^ (r[8] as u32)) as u64;
                r[9] = (9963u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (29996u32 << 16)) as u64;
                r[21] = ((r[19] as u32)
                    .wrapping_mul((r[9] as u32))
                    .wrapping_add((r[22] as u32))) as u64;
                r[9] = ((r[21] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(149u32)) as u64;
                r[9] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[22] = ((r[23] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = (17188u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (29573u32 << 16)) as u64;
                r[23] = ((r[22] as u32)
                    .wrapping_mul((r[9] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[8] = (9275u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (63682u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (57700u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (36872u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[9] = ((r[21] as u32) ^ (r[8] as u32)) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[22] as u32))) as u64;
                r[11] = (10927u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (24758u32 << 16)) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[23] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(27)) as u64;
                r[13] = ((r[8] as u32).rotate_right(2)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[19] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[21] = ((r[19] as u32) ^ (r[11] as u32)) as u64;
                r[22] = ((r[21] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[22] as u32).rotate_right(24)) as u64;
                r[10] = ((r[21] as u32).rotate_right(2)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[23] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[8] = (39306u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (4664u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (25124u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (9145u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[24] = ((r[19] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[21] = ((r[21] as u32).wrapping_add((r[24] as u32))) as u64;
                r[8] = (3961u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (49762u32 << 16)) as u64;
                r[0] = ((r[21] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[21]) as u64;
                r[2] = (r[24]) as u64;
                r[3] = (r[23]) as u64;
                r[4] = (52274u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (3179u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[22] = ((r[22] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[8] = (36826u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (18763u32 << 16)) as u64;
                r[8] = ((r[22] as u32).wrapping_mul((r[8] as u32))) as u64;
                r[23] = ((r[23] as u32) ^ (r[8] as u32)) as u64;
                r[8] = (65457u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (18065u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (40280u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (32999u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[24] = ((r[24] as u32).wrapping_add((r[0] as u32))) as u64;
                r[21] = ((r[21] as u32) ^ (r[24] as u32)) as u64;
                r[8] = (34720u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (40607u32 << 16)) as u64;
                r[0] = ((r[21] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[21]) as u64;
                r[2] = (r[24]) as u64;
                r[3] = (r[23]) as u64;
                r[4] = (1894u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (27033u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[22] as u32) ^ (r[0] as u32)) as u64;
                r[9] = ((r[23] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[24] as u32))) as u64;
                r[11] = ((r[21] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[11] as u32).rotate_right(13)) as u64;
                r[9] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(391u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(25)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = (14608u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (12748u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(31)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(76u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[10] as u32).rotate_right(9)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[8] as u32).rotate_right(8)) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(384u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[8] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(420u32)) as u64;
                r[11] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[19] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = (45950u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (32830u32 << 16)) as u64;
                r[24] = ((r[19] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[23] = ((r[8] as u32) ^ (r[24] as u32).rotate_right(19)) as u64;
                r[21] = ((r[9] as u32).wrapping_sub((r[23] as u32))) as u64;
                r[8] = (8883u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (62795u32 << 16)) as u64;
                r[0] = ((r[21] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[21]) as u64;
                r[2] = (r[23]) as u64;
                r[3] = (r[24]) as u64;
                r[4] = (37208u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (39929u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[22] = ((r[19] as u32).wrapping_add((r[0] as u32))) as u64;
                block = if ((r[22] as u32) & (1 << 23)) == 0 {
                    0x102f358ac
                } else {
                    0x102f3586c
                };
                continue;
            }
            0x102f3586c => {
                r[8] = ((r[24] as u32).wrapping_sub((r[21] as u32))) as u64;
                r[9] = ((r[23] as u32) ^ (r[8] as u32).rotate_right(13)) as u64;
                r[10] = ((r[9] as u32) ^ (r[21] as u32)) as u64;
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[11] = ((r[8] as u32).rotate_right(2)) as u64;
                r[12] = (4294957742u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (4294939840u32) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[23] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[23] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(496u32)) as u64;
                r[9] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[21] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[24] = ((r[8] as u32) ^ (r[22] as u32)) as u64;
                block = 0x102f358ac;
            }
            0x102f358ac => {
                r[8] = ((r[21] as u32) >> 29) as u64;
                r[19] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[26] = (58926u32) as u64;
                r[26] = (((r[26] as u32) & 65535u32) | (13740u32 << 16)) as u64;
                r[27] = (14314u32) as u64;
                r[27] = (((r[27] as u32) & 65535u32) | (35635u32 << 16)) as u64;
                r[28] = (12837u32) as u64;
                r[28] = (((r[28] as u32) & 65535u32) | (23934u32 << 16)) as u64;
                r[20] = (37330u32) as u64;
                r[20] = (((r[20] as u32) & 65535u32) | (877u32 << 16)) as u64;
                block = 0x102f358d4;
            }
            0x102f358d4 => {
                r[8] = ((r[24] as u32) ^ (r[22] as u32)) as u64;
                r[8] = ((r[8] as u32).rotate_right(20)) as u64;
                r[9] = (26201u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = (4294937266u32) as u64;
                r[9] = ((r[22] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[23] as u32))) as u64;
                r[9] = ((r[8] as u32) ^ (r[22] as u32)) as u64;
                r[24] = ((r[8] as u32) ^ (r[24] as u32)) as u64;
                r[10] = ((r[24] as u32).rotate_right(17)) as u64;
                r[11] = ((r[9] as u32).rotate_right(25)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[22] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[22] as u32).rotate_right(31)) as u64;
                r[23] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[26] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (46786u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (30966u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[24] as u32).wrapping_add((r[0] as u32))) as u64;
                r[25] = ((r[22] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[23] as u32).wrapping_sub((r[25] as u32))) as u64;
                r[22] = ((r[9] as u32).wrapping_add((r[27] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[22] as u32))) as u64;
                r[24] = ((r[8] as u32).wrapping_add((r[28] as u32))) as u64;
                r[0] = ((r[8] as u32).wrapping_add((r[20] as u32))) as u64;
                r[1] = (r[24]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (16290u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (38170u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[23] = ((r[25] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[22] = ((r[22] as u32).wrapping_add((r[23] as u32))) as u64;
                r[24] = ((r[24] as u32) ^ (r[21] as u32)) as u64;
                carry = (r[19] as u32) >= 1u32;
                r[19] = ((r[19] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[19] as u32) == 0;
                negative = ((r[19] as u32) >> 31) != 0;
                block = if !zero { 0x102f358d4 } else { 0x102f35978 };
                continue;
            }
            0x102f35978 => {
                block = if ((r[22] as u32) & (1 << 21)) == 0 {
                    0x102f359f0
                } else {
                    0x102f3597c
                };
                continue;
            }
            0x102f3597c => {
                r[8] = (59021u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (3342u32 << 16)) as u64;
                r[0] = ((r[21] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[21]) as u64;
                r[2] = (r[23]) as u64;
                r[3] = (r[22]) as u64;
                r[4] = (9867u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (49292u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[24] = ((r[0] as u32).wrapping_add((r[24] as u32))) as u64;
                r[23] = ((r[24] as u32) ^ (r[23] as u32)) as u64;
                r[8] = (34115u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (61029u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[24]) as u64;
                r[3] = (r[22]) as u64;
                r[4] = (22028u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (45253u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[0] as u32).wrapping_add((r[21] as u32))) as u64;
                r[9] = ((r[8] as u32).rotate_right(3)) as u64;
                r[10] = ((r[23] as u32).rotate_right(6)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[24] as u32)) as u64;
                r[10] = ((r[9] as u32).rotate_right(24)) as u64;
                r[23] = ((r[23] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[21] = ((r[8] as u32).wrapping_sub((r[23] as u32))) as u64;
                r[24] = ((r[9] as u32) ^ (r[22] as u32)) as u64;
                block = 0x102f359f0;
            }
            0x102f359f0 => {
                r[28] = (4360458240u64) as u64;
                r[28] = ((r[28]).wrapping_add(1256u64)) as u64;
                r[8] = ((r[21] as u32) ^ (r[24] as u32)) as u64;
                r[9] = ((r[8] as u32).rotate_right(8)) as u64;
                r[10] = ((r[21] as u32).rotate_right(30)) as u64;
                r[10] = ((r[23] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[22] as u32) ^ (r[9] as u32).rotate_right(29)) as u64;
                r[11] = ((r[21] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[19] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[21] = ((r[19] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = (36607u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (7591u32 << 16)) as u64;
                r[8] = ((r[21] as u32).wrapping_mul((r[8] as u32))) as u64;
                r[22] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[8] = ((r[22] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(170u32)) as u64;
                r[8] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[23] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = (48790u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (9830u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (3940u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (1625u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32) ^ (r[0] as u32)) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(184u32)) as u64;
                r[9] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[21] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[22] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[23] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = (61092u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (31450u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(220u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(255u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(270u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[8] as u32).rotate_right(20)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(30)) as u64;
                r[13] = ((r[8] as u32).rotate_right(7)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[12] = ((r[10] as u32).rotate_right(19)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[8] as u32).rotate_right(26)) as u64;
                r[13] = ((r[11] as u32).rotate_right(6)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[22] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[19] = ((r[10] as u32) ^ (r[22] as u32).rotate_right(15)) as u64;
                r[9] = ((r[19] as u32).rotate_right(25)) as u64;
                r[10] = ((r[22] as u32).rotate_right(8)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[21] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = (4294967288u32) as u64;
                r[20] = ((r[9] as u32) | !((r[21] as u32) >> 28)) as u64;
                r[24] = (16085u32) as u64;
                r[24] = (((r[24] as u32) & 65535u32) | (24449u32 << 16)) as u64;
                r[25] = (31919u32) as u64;
                r[25] = (((r[25] as u32) & 65535u32) | (46596u32 << 16)) as u64;
                r[26] = (10202u32) as u64;
                r[26] = (((r[26] as u32) & 65535u32) | (61854u32 << 16)) as u64;
                block = 0x102f35b28;
            }
            0x102f35b28 => {
                r[23] = ((r[8] as u32) ^ (r[19] as u32)) as u64;
                r[22] = ((r[23] as u32)
                    .wrapping_mul((r[24] as u32))
                    .wrapping_add((r[22] as u32))) as u64;
                r[0] = ((r[22] as u32).wrapping_add((r[25] as u32))) as u64;
                r[1] = (r[22]) as u64;
                r[2] = (r[23]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (52904u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (55322u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[19] = ((r[0] as u32) ^ (r[19] as u32)) as u64;
                r[23] = ((r[23] as u32).wrapping_sub((r[19] as u32))) as u64;
                r[22] = ((r[23] as u32).wrapping_add((r[22] as u32))) as u64;
                r[0] = ((r[22] as u32).wrapping_add((r[26] as u32))) as u64;
                r[1] = (r[22]) as u64;
                r[2] = (r[23]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (39583u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (6703u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[19] = ((r[19] as u32).wrapping_add((r[0] as u32))) as u64;
                r[8] = ((r[23] as u32) ^ (r[21] as u32)) as u64;
                carry = (r[20] as u32).overflowing_add(1u32).1;
                r[20] = ((r[20] as u32).wrapping_add(1u32)) as u64;
                zero = (r[20] as u32) == 0;
                negative = ((r[20] as u32) >> 31) != 0;
                block = if !carry { 0x102f35b28 } else { 0x102f35b84 };
                continue;
            }
            0x102f35b84 => {
                r[9] = (((r[19] as u32) >> 6) & 7u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(1u32)) as u64;
                r[10] = (35679u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (1179u32 << 16)) as u64;
                r[11] = (11953u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (29982u32 << 16)) as u64;
                r[12] = (8485u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (18295u32 << 16)) as u64;
                block = 0x102f35ba4;
            }
            0x102f35ba4 => {
                r[13] = ((r[21] as u32).rotate_right(17)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[8] as u32).rotate_right(30)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[22] as u32))) as u64;
                r[14] = ((r[13] as u32) ^ (r[21] as u32)) as u64;
                r[15] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[15] as u32) ^ (r[8] as u32)) as u64;
                r[13] = ((r[13] as u32) ^ (r[8] as u32).rotate_right(10)) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[14] as u32) ^ (r[8] as u32)) as u64;
                r[13] = ((r[8] as u32) ^ (r[13] as u32)) as u64;
                r[15] = ((r[13] as u32).rotate_right(5)) as u64;
                r[14] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[8] = ((r[14] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[15] = ((r[13] as u32).rotate_right(31)) as u64;
                r[15] = ((r[15] as u32).wrapping_add(770u32)) as u64;
                r[16] = ((r[8] as u32).wrapping_sub(1073u32)) as u64;
                r[14] = ((r[16] as u32) ^ (r[14] as u32)) as u64;
                r[14] = ((r[14] as u32) ^ (r[15] as u32)) as u64;
                r[8] = ((r[14] as u32) ^ (r[8] as u32)) as u64;
                r[15] = ((r[8] as u32) & 255u32) as u64;
                r[15] = ((r[15] as u32).wrapping_add(240u32)) as u64;
                r[15] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[15] as u32) as u64) as usize]) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[14] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[15] = ((r[14] as u32) & 255u32) as u64;
                r[15] = ((r[15] as u32).wrapping_add(335u32)) as u64;
                r[15] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[15] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[8] as u32))) as u64;
                r[22] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[22] as u32).rotate_right(6)) as u64;
                r[15] = ((r[8] as u32).rotate_right(7)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[21] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[19] as u32)) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                negative = ((r[9] as u32) >> 31) != 0;
                block = if !zero { 0x102f35ba4 } else { 0x102f35c44 };
                continue;
            }
            0x102f35c44 => {
                r[8] = ((r[8] as u32).wrapping_sub((r[21] as u32))) as u64;
                r[9] = (15544u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (22904u32 << 16)) as u64;
                r[9] = ((r[8] as u32)
                    .wrapping_mul((r[9] as u32))
                    .wrapping_add((r[22] as u32))) as u64;
                r[10] = ((r[9] as u32).rotate_right(27)) as u64;
                r[11] = (4294938435u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (4294950776u32) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[19] as u32)) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[21] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(30)) as u64;
                r[12] = ((r[12] as u32).wrapping_add(1063u32)) as u64;
                r[13] = (4294959182u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[13] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = (12617u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (12762u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[9] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(244u32)) as u64;
                r[11] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = (55603u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (59237u32 << 16)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(30)) as u64;
                r[13] = (4294945703u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294951491u32) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[13] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(30)) as u64;
                r[13] = ((r[11] as u32).rotate_right(28)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = ((r[12] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(441u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[19] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[21] = ((r[10] as u32).wrapping_sub((r[19] as u32))) as u64;
                r[9] = ((r[21] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(497u32)) as u64;
                r[9] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[22] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[8] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = (9026u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (19840u32 << 16)) as u64;
                r[23] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = (55485u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (63269u32 << 16)) as u64;
                r[0] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (65454u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (53704u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[24] = ((r[19] as u32).wrapping_add((r[0] as u32))) as u64;
                r[8] = ((r[24] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(259u32)) as u64;
                r[8] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[21] = ((r[21] as u32) ^ (r[8] as u32)) as u64;
                r[8] = (40426u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (12256u32 << 16)) as u64;
                r[0] = ((r[21] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[21]) as u64;
                r[2] = (r[24]) as u64;
                r[3] = (r[23]) as u64;
                r[4] = (27068u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (47738u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[22] as u32) ^ (r[0] as u32)) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(273u32)) as u64;
                r[9] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[10] = ((r[23] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[24] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[21] as u32))) as u64;
                r[9] = ((r[12] as u32).rotate_right(5)) as u64;
                r[9] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[8] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[8] as u32).rotate_right(26)) as u64;
                r[13] = ((r[9] as u32).rotate_right(10)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[21] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[24] = ((r[12] as u32) ^ (r[21] as u32).rotate_right(15)) as u64;
                r[10] = (((r[24] as u32) >> 5) & 7u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(1u32)) as u64;
                r[11] = (4751u32) as u64;
                r[12] = (4294953852u32) as u64;
                r[13] = (4294938165u32) as u64;
                r[14] = (60256u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (59301u32 << 16)) as u64;
                block = 0x102f35e00;
            }
            0x102f35e00 => {
                r[15] = ((r[21] as u32) & 255u32) as u64;
                r[15] = ((r[15] as u32).wrapping_add(511u32)) as u64;
                r[15] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[15] as u32) as u64) as usize]) as u64;
                r[9] = ((r[15] as u32) ^ (r[9] as u32)) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[15] = ((r[9] as u32).wrapping_add((r[21] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[16] = ((r[9] as u32).rotate_right(23)) as u64;
                r[17] = ((r[15] as u32).rotate_right(18)) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[17] as u32))) as u64;
                r[8] = ((r[16] as u32) ^ (r[8] as u32)) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[16] = ((r[15] as u32).rotate_right(8)) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[11] as u32))) as u64;
                r[17] = ((r[8] as u32).wrapping_sub(3903u32)) as u64;
                r[16] = ((r[16] as u32) ^ (r[17] as u32)) as u64;
                r[9] = ((r[16] as u32).wrapping_add((r[9] as u32))) as u64;
                r[16] = ((r[9] as u32).rotate_right(1)) as u64;
                r[17] = ((r[15] as u32).rotate_right(3)) as u64;
                r[8] = ((r[17] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[16] as u32))) as u64;
                r[15] = ((r[15] as u32) ^ (r[8] as u32).rotate_right(22)) as u64;
                r[16] = ((r[15] as u32).rotate_right(20)) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[12] as u32))) as u64;
                r[17] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[17] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[16] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[21] = ((r[8] as u32)
                    .wrapping_mul((r[14] as u32))
                    .wrapping_add((r[15] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[24] as u32)) as u64;
                carry = (r[10] as u32) >= 1u32;
                r[10] = ((r[10] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[10] as u32) == 0;
                negative = ((r[10] as u32) >> 31) != 0;
                block = if !zero { 0x102f35e00 } else { 0x102f35e84 };
                continue;
            }
            0x102f35e84 => {
                block = if ((r[21] as u32) & (1 << 24)) == 0 {
                    0x102f35ee0
                } else {
                    0x102f35e88
                };
                continue;
            }
            0x102f35e88 => {
                r[22] = ((r[9] as u32).wrapping_sub((r[24] as u32))) as u64;
                r[9] = (64387u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (53768u32 << 16)) as u64;
                r[23] = ((r[22] as u32)
                    .wrapping_mul((r[9] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[8] = (41452u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (47703u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (57286u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (19123u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[9] = ((r[0] as u32).wrapping_add((r[24] as u32))) as u64;
                r[8] = (11175u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (16130u32 << 16)) as u64;
                r[10] = ((r[9] as u32)
                    .wrapping_mul((r[8] as u32))
                    .wrapping_add((r[22] as u32))) as u64;
                r[8] = ((r[23] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = (23337u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (12091u32 << 16)) as u64;
                r[24] = ((r[8] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[21] as u32)) as u64;
                block = 0x102f35ee0;
            }
            0x102f35ee0 => {
                block = if ((r[24] as u32) & (1 << 3)) == 0 {
                    0x102f35f20
                } else {
                    0x102f35ee4
                };
                continue;
            }
            0x102f35ee4 => {
                r[9] = ((r[9] as u32).wrapping_sub((r[21] as u32))) as u64;
                r[10] = ((r[9] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(329u32)) as u64;
                r[10] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[8] as u32).rotate_right(25)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[21] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(11)) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[8] as u32).rotate_right(31)) as u64;
                r[12] = ((r[9] as u32).rotate_right(1)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[21] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[24] as u32)) as u64;
                block = 0x102f35f20;
            }
            0x102f35f20 => {
                r[9] = ((r[9] as u32).wrapping_sub((r[24] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[21] as u32))) as u64;
                r[10] = ((r[9] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(145u32)) as u64;
                r[10] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[8] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[24] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(7)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[21] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(29)) as u64;
                r[13] = (4294938467u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294940139u32) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[13] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[8] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(23u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(26)) as u64;
                r[13] = (29731u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (30623u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = (56815u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (10217u32 << 16)) as u64;
                r[10] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[10] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(444u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(5)) as u64;
                r[13] = (11536u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (5396u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[10] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(494u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(18u32)) as u64;
                r[9] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(74u32)) as u64;
                r[11] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[15] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[15] as u32).rotate_right(2)) as u64;
                r[14] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[8] = ((r[14] as u32).wrapping_add((r[15] as u32))) as u64;
                r[13] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[8] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = (4294967288u32) as u64;
                r[9] = ((r[9] as u32) | !((r[8] as u32) >> 9)) as u64;
                r[10] = (26729u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (32260u32 << 16)) as u64;
                r[11] = (4294946616u32) as u64;
                r[12] = (25053u32) as u64;
                block = 0x102f36044;
            }
            0x102f36044 => {
                r[15] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[10] as u32))) as u64;
                r[14] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32).rotate_right(11)) as u64;
                r[15] = ((r[15] as u32) ^ (r[13] as u32).rotate_right(29)) as u64;
                r[16] = ((r[14] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[16] = ((r[16] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(439u32)) as u64;
                r[16] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[13] = ((r[13] as u32) ^ (r[16] as u32)) as u64;
                r[16] = ((r[13] as u32).rotate_right(2)) as u64;
                r[15] = ((r[16] as u32).wrapping_add((r[15] as u32))) as u64;
                r[14] = ((r[16] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[13] as u32))) as u64;
                r[16] = ((r[15] as u32).rotate_right(19)) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[11] as u32))) as u64;
                r[17] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[14] = ((r[17] as u32) ^ (r[14] as u32)) as u64;
                r[14] = ((r[14] as u32) ^ (r[16] as u32)) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[15] = ((r[15] as u32) ^ (r[8] as u32)) as u64;
                carry = (r[9] as u32).overflowing_add(1u32).1;
                r[9] = ((r[9] as u32).wrapping_add(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                negative = ((r[9] as u32) >> 31) != 0;
                block = if !carry { 0x102f36044 } else { 0x102f360a4 };
                continue;
            }
            0x102f360a4 => {
                r[19] = ((r[15] as u32) ^ (r[13] as u32).rotate_right(3)) as u64;
                r[9] = ((r[14] as u32).wrapping_add((r[19] as u32))) as u64;
                r[10] = (5975u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (18457u32 << 16)) as u64;
                r[21] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[22] = ((r[8] as u32).wrapping_sub((r[21] as u32))) as u64;
                r[23] = ((r[13] as u32).wrapping_sub((r[22] as u32))) as u64;
                r[8] = (17781u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (4164u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (36580u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (26727u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[19] = ((r[19] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[20] = ((r[19] as u32) ^ (r[21] as u32)) as u64;
                r[8] = ((r[22] as u32).wrapping_sub((r[20] as u32))) as u64;
                r[9] = (35076u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (23219u32 << 16)) as u64;
                r[21] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[21] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(124u32)) as u64;
                r[8] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[22] = ((r[8] as u32).wrapping_add((r[23] as u32))) as u64;
                r[23] = ((r[19] as u32).wrapping_sub((r[22] as u32))) as u64;
                r[8] = (57635u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (32291u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (61065u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (50586u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[20] as u32) ^ (r[0] as u32)) as u64;
                r[9] = ((r[8] as u32).rotate_right(5)) as u64;
                r[10] = (15075u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = (22479u32) as u64;
                r[10] = ((r[23] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[21] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[22] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[19] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[8] as u32).rotate_right(26)) as u64;
                r[13] = ((r[11] as u32).rotate_right(14)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[9] as u32).rotate_right(17)) as u64;
                r[12] = ((r[10] as u32).rotate_right(2)) as u64;
                r[13] = ((r[9] as u32).rotate_right(5)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[11] as u32).rotate_right(2)) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[12] as u32).rotate_right(25)) as u64;
                r[13] = ((r[8] as u32).rotate_right(10)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[9] = (21651u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (42163u32 << 16)) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[9] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(165u32)) as u64;
                r[8] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[8] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[21] = ((r[13] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[11] = (4294967288u32) as u64;
                r[19] = ((r[11] as u32) | !((r[21] as u32) >> 7)) as u64;
                r[20] = (3233u32) as u64;
                r[20] = (((r[20] as u32) & 65535u32) | (17569u32 << 16)) as u64;
                r[24] = (17832u32) as u64;
                r[24] = (((r[24] as u32) & 65535u32) | (28058u32 << 16)) as u64;
                block = 0x102f361dc;
            }
            0x102f361dc => {
                r[11] = ((r[8] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(289u32)) as u64;
                r[11] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[9] as u32).rotate_right(20)) as u64;
                r[12] = ((r[10] as u32).rotate_right(15)) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[8] as u32).rotate_right(29)) as u64;
                r[12] = ((r[9] as u32).rotate_right(6)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[8] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[25] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[22] = ((r[9] as u32).wrapping_add((r[20] as u32))) as u64;
                r[9] = ((r[22] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(76u32)) as u64;
                r[9] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[23] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[24] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (33837u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (25839u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[10] = ((r[25] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[9] = ((r[22] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[9] as u32) ^ (r[23] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[21] as u32)) as u64;
                carry = (r[19] as u32).overflowing_add(1u32).1;
                r[19] = ((r[19] as u32).wrapping_add(1u32)) as u64;
                zero = (r[19] as u32) == 0;
                negative = ((r[19] as u32) >> 31) != 0;
                block = if !carry { 0x102f361dc } else { 0x102f3626c };
                continue;
            }
            0x102f3626c => {
                r[10] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[9] as u32) ^ (r[21] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(13)) as u64;
                r[13] = (4294946164u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (27369u32) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[13] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[8] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(330u32)) as u64;
                r[10] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[19] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[22] = ((r[19] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[22] as u32).rotate_right(25)) as u64;
                r[10] = (26209u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[19] as u32).wrapping_add(2142u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[21] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = (4294967288u32) as u64;
                r[9] = ((r[9] as u32) | !((r[21] as u32) >> 5)) as u64;
                r[10] = (58594u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (51497u32 << 16)) as u64;
                block = 0x102f362d4;
            }
            0x102f362d4 => {
                r[8] = ((r[8] as u32).wrapping_add((r[22] as u32))) as u64;
                r[11] = ((r[8] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(238u32)) as u64;
                r[11] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[19] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(277u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[12] = ((r[22] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[13] as u32) ^ (r[8] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[8] as u32).rotate_right(28)) as u64;
                r[13] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[13] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(323u32)) as u64;
                r[13] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[8] as u32).rotate_right(8)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[14] = ((r[12] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(441u32)) as u64;
                r[14] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[14] as u32)) as u64;
                r[19] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[22] = ((r[19] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[21] as u32)) as u64;
                carry = (r[9] as u32).overflowing_add(1u32).1;
                r[9] = ((r[9] as u32).wrapping_add(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                negative = ((r[9] as u32) >> 31) != 0;
                block = if !carry { 0x102f362d4 } else { 0x102f36348 };
                continue;
            }
            0x102f36348 => {
                block = if ((r[22] as u32) & (1 << 6)) != 0 {
                    0x102f375e4
                } else {
                    0x102f3634c
                };
                continue;
            }
            0x102f3634c => {
                block = if ((r[21] as u32) & (1 << 13)) != 0 {
                    0x102f37648
                } else {
                    0x102f36350
                };
                continue;
            }
            0x102f36350 => {
                block = if ((r[22] as u32) & (1 << 4)) == 0 {
                    0x102f36394
                } else {
                    0x102f36354
                };
                continue;
            }
            0x102f36354 => {
                r[8] = ((r[8] as u32).wrapping_add((r[21] as u32))) as u64;
                r[9] = ((r[19] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[9] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(257u32)) as u64;
                r[10] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[21] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(1)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub(2686u32)) as u64;
                r[12] = (17254u32) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[8] as u32).rotate_right(3)) as u64;
                r[19] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[21] = ((r[19] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[22] as u32)) as u64;
                block = 0x102f36394;
            }
            0x102f36394 => {
                r[9] = ((r[8] as u32).wrapping_sub((r[21] as u32))) as u64;
                r[23] = ((r[19] as u32) ^ (r[9] as u32).rotate_right(16)) as u64;
                r[8] = ((r[23] as u32) ^ (r[22] as u32)) as u64;
                r[10] = ((r[8] as u32).rotate_right(16)) as u64;
                r[11] = ((r[23] as u32).rotate_right(29)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[21] as u32))) as u64;
                carry = (r[11] as u32).overflowing_add((r[10] as u32)).1;
                r[21] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                zero = (r[21] as u32) == 0;
                negative = ((r[21] as u32) >> 31) != 0;
                block = if !negative { 0x102f36454 } else { 0x102f363b4 };
                continue;
            }
            0x102f363b4 => {
                r[9] = ((r[9] as u32) ^ (r[8] as u32).rotate_right(1)) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[23] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(25)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[8] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(106u32)) as u64;
                r[11] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[19] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[22] = ((r[8] as u32).wrapping_add((r[19] as u32))) as u64;
                r[8] = (60640u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (26089u32 << 16)) as u64;
                r[23] = ((r[22] as u32)
                    .wrapping_mul((r[8] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[8] = (52255u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (39553u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (564u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (37352u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[19] = ((r[19] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[22] = ((r[22] as u32).wrapping_add((r[19] as u32))) as u64;
                r[8] = (55276u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (15592u32 << 16)) as u64;
                r[23] = ((r[22] as u32)
                    .wrapping_mul((r[8] as u32))
                    .wrapping_add((r[23] as u32))) as u64;
                r[8] = (44230u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (41223u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (15720u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (61206u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32).wrapping_add((r[0] as u32))) as u64;
                r[9] = ((r[22] as u32) ^ (r[21] as u32)) as u64;
                block = 0x102f36454;
            }
            0x102f36454 => {
                r[9] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = (31149u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (39162u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[23] as u32)) as u64;
                r[11] = ((r[21] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[21] as u32)) as u64;
                r[12] = ((r[8] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(142u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[19] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[19] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(16u32)) as u64;
                r[10] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[21] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[21] as u32).rotate_right(28)) as u64;
                r[22] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[23] = ((r[22] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = (26976u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (50573u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (6961u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (17583u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[24] = ((r[19] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[21] = ((r[21] as u32).wrapping_add((r[24] as u32))) as u64;
                r[8] = (52248u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (19199u32 << 16)) as u64;
                r[0] = ((r[21] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[21]) as u64;
                r[2] = (r[24]) as u64;
                r[3] = (r[23]) as u64;
                r[4] = (60502u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (47403u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[22] = ((r[22] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[23] = ((r[23] as u32) ^ (r[22] as u32)) as u64;
                r[8] = (17351u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (14721u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (22117u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (41437u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[24] as u32).wrapping_add((r[0] as u32))) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(442u32)) as u64;
                r[9] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[21] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[22] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[23] as u32) ^ (r[10] as u32).rotate_right(15)) as u64;
                r[12] = ((r[11] as u32).rotate_right(15)) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(17)) as u64;
                r[13] = ((r[8] as u32).rotate_right(24)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(10)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[8] as u32).rotate_right(22)) as u64;
                r[13] = (4294960728u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294949361u32) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(12)) as u64;
                r[13] = ((r[8] as u32).rotate_right(29)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[12] = ((r[10] as u32).rotate_right(11)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = (41728u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (21357u32 << 16)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[8] as u32).rotate_right(9)) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[8] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[8] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(436u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(244u32)) as u64;
                r[12] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[12] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[8] as u32).rotate_right(26)) as u64;
                r[13] = (4294939834u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294936729u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[21] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[11] = (((r[21] as u32) >> 9) & 7u32) as u64;
                r[19] = ((r[11] as u32).wrapping_add(1u32)) as u64;
                r[20] = (30613u32) as u64;
                r[26] = (10131u32) as u64;
                r[24] = (4294939096u32) as u64;
                r[25] = (31701u32) as u64;
                r[27] = (3605u32) as u64;
                r[27] = (((r[27] as u32) & 65535u32) | (37016u32 << 16)) as u64;
                block = 0x102f36628;
            }
            0x102f36628 => {
                r[11] = ((r[9] as u32).rotate_right(13)) as u64;
                r[12] = (20851u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (7317u32) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[8] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[11] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (39274u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (60545u32 << 16)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[8] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(278u32)) as u64;
                r[11] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = (54431u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (18863u32 << 16)) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[11] = ((r[8] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(30u32)) as u64;
                r[11] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(21)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[20] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[26] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[28] = ((r[10] as u32) ^ (r[9] as u32).rotate_right(9)) as u64;
                r[22] = ((r[28] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[22] as u32).rotate_right(30)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[24] as u32))) as u64;
                r[10] = ((r[28] as u32).wrapping_add((r[25] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[23] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[27] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (1472u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (45370u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[10] = ((r[28] as u32).wrapping_add((r[0] as u32))) as u64;
                r[28] = (4360458240u64) as u64;
                r[28] = ((r[28]).wrapping_add(1256u64)) as u64;
                r[8] = ((r[10] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(318u32)) as u64;
                r[8] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[8] = ((r[22] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[23] as u32) ^ (r[8] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[21] as u32)) as u64;
                carry = (r[19] as u32) >= 1u32;
                r[19] = ((r[19] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[19] as u32) == 0;
                negative = ((r[19] as u32) >> 31) != 0;
                block = if !zero { 0x102f36628 } else { 0x102f36714 };
                continue;
            }
            0x102f36714 => {
                block = if ((r[9] as u32) & (1 << 27)) == 0 {
                    0x102f36740
                } else {
                    0x102f36718
                };
                continue;
            }
            0x102f36718 => {
                r[11] = ((r[21] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(242u32)) as u64;
                r[11] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[11] = ((r[21] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = (36532u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (59657u32 << 16)) as u64;
                r[21] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f36740;
            }
            0x102f36740 => {
                r[11] = (((r[21] as u32) >> 16) & 7u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(1u32)) as u64;
                r[12] = (56829u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (21995u32 << 16)) as u64;
                r[13] = (21280u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (12744u32 << 16)) as u64;
                r[14] = (15082u32) as u64;
                r[15] = (4294956411u32) as u64;
                block = 0x102f36760;
            }
            0x102f36760 => {
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[8] = ((r[10] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[16] = ((r[8] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(424u32)) as u64;
                r[16] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[9] = ((r[16] as u32).wrapping_add((r[9] as u32))) as u64;
                r[16] = ((r[9] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(439u32)) as u64;
                r[16] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[10] = ((r[16] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[8] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[9] as u32).rotate_right(22)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[16] = ((r[8] as u32).rotate_right(11)) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[14] as u32))) as u64;
                r[17] = ((r[10] as u32).wrapping_add((r[15] as u32))) as u64;
                r[16] = ((r[16] as u32) ^ (r[17] as u32)) as u64;
                r[9] = ((r[16] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[21] as u32)) as u64;
                carry = (r[11] as u32) >= 1u32;
                r[11] = ((r[11] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[11] as u32) == 0;
                negative = ((r[11] as u32) >> 31) != 0;
                block = if !zero { 0x102f36760 } else { 0x102f367c4 };
                continue;
            }
            0x102f367c4 => {
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(17)) as u64;
                r[8] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = (33786u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (22796u32 << 16)) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[21] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(6)) as u64;
                r[13] = (6597u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (29813u32) as u64;
                r[13] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[8] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[19] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[19] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(469u32)) as u64;
                r[9] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[24] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[23] = ((r[8] as u32) ^ (r[24] as u32).rotate_right(13)) as u64;
                r[22] = ((r[23] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = (43991u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (2577u32 << 16)) as u64;
                r[0] = ((r[22] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[22]) as u64;
                r[2] = (r[23]) as u64;
                r[3] = (r[24]) as u64;
                r[4] = (7591u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (4190u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[21] = ((r[0] as u32) ^ (r[19] as u32)) as u64;
                r[8] = (((r[21] as u32) >> 14) & 7u32) as u64;
                r[19] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[26] = (62403u32) as u64;
                r[26] = (((r[26] as u32) & 65535u32) | (41122u32 << 16)) as u64;
                r[27] = (38721u32) as u64;
                r[27] = (((r[27] as u32) & 65535u32) | (40568u32 << 16)) as u64;
                r[28] = (57267u32) as u64;
                r[28] = (((r[28] as u32) & 65535u32) | (15578u32 << 16)) as u64;
                r[20] = (4158u32) as u64;
                r[25] = (4294940848u32) as u64;
                block = 0x102f36878;
            }
            0x102f36878 => {
                r[8] = (37918u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (17263u32 << 16)) as u64;
                r[8] = ((r[22] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[24] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[8] as u32).rotate_right(12)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[23] as u32))) as u64;
                r[10] = (50079u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (13224u32 << 16)) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[24] = ((r[10] as u32) ^ (r[22] as u32)) as u64;
                r[22] = ((r[8] as u32).wrapping_sub((r[24] as u32))) as u64;
                r[8] = ((r[9] as u32).wrapping_add((r[22] as u32))) as u64;
                r[23] = ((r[8] as u32).wrapping_add((r[26] as u32))) as u64;
                r[0] = ((r[8] as u32).wrapping_add((r[27] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (54380u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (52950u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[24] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[9] = ((r[8] as u32)
                    .wrapping_mul((r[28] as u32))
                    .wrapping_add((r[22] as u32))) as u64;
                r[10] = ((r[23] as u32) ^ (r[9] as u32).rotate_right(8)) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[20] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[25] as u32))) as u64;
                r[8] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[8] as u32).rotate_right(31)) as u64;
                r[12] = ((r[10] as u32).rotate_right(18)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[9] as u32).rotate_right(20)) as u64;
                r[23] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[22] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[24] = ((r[9] as u32) ^ (r[21] as u32)) as u64;
                carry = (r[19] as u32) >= 1u32;
                r[19] = ((r[19] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[19] as u32) == 0;
                negative = ((r[19] as u32) >> 31) != 0;
                block = if !zero { 0x102f36878 } else { 0x102f3690c };
                continue;
            }
            0x102f3690c => {
                r[8] = ((r[22] as u32).rotate_right(2)) as u64;
                r[9] = (4294946106u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = (31367u32) as u64;
                r[9] = ((r[21] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[24] as u32))) as u64;
                r[9] = ((r[8] as u32).rotate_right(26)) as u64;
                r[10] = ((r[22] as u32).rotate_right(23)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[23] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[9] as u32).rotate_right(28)) as u64;
                r[11] = (4294941823u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (23641u32) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[21] as u32)) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[22] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(14)) as u64;
                r[13] = (26151u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (6140u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[13] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[8] as u32).rotate_right(24)) as u64;
                r[13] = (4294935871u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (15885u32) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = (14774u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (14777u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(499u32)) as u64;
                r[20] = (4360458240u64) as u64;
                r[20] = ((r[20]).wrapping_add(1256u64)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[10] as u32).rotate_right(24)) as u64;
                r[8] = ((r[8] as u32) ^ (r[10] as u32).rotate_right(24)) as u64;
                r[9] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(184u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = (10642u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (20310u32 << 16)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(492u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[10] as u32).rotate_right(31)) as u64;
                r[12] = (41573u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (62142u32 << 16)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[8] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(16u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = (14233u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (13232u32 << 16)) as u64;
                r[8] = ((r[11] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[8] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(16u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(348u32)) as u64;
                r[12] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[9] as u32).rotate_right(25)) as u64;
                r[13] = ((r[8] as u32).rotate_right(22)) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(14)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(10)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[19] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[19] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(20u32)) as u64;
                r[8] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[21] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[22] = ((r[10] as u32) ^ (r[21] as u32)) as u64;
                r[8] = ((r[22] as u32).rotate_right(23)) as u64;
                r[23] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = (58004u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (31901u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (14638u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (3702u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32) ^ (r[0] as u32)) as u64;
                r[9] = ((r[21] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = (19074u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (2636u32 << 16)) as u64;
                r[10] = ((r[9] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[22] as u32))) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(45u32)) as u64;
                r[11] =
                    (TABLE[((r[20] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[23] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] & 4294967295u64) | ((r[10] & 4294967295u64) << 32)) as u64;
                r[12] = (r[9]) as u64;
                r[12] = ((r[12] & 4294967295u64) | ((r[8] & 4294967295u64) << 32)) as u64;
                r[8] = (u64::from_le_bytes(file[0..8].try_into().unwrap())) as u64;
                r[13] = (file[8]) as u64;
                r[14] = (file[9]) as u64;
                r[15] = (file[10]) as u64;
                r[16] = (file[11]) as u64;
                r[17] = (file[12]) as u64;
                r[0] = (file[13]) as u64;
                r[1] = (file[14]) as u64;
                r[2] = (r[13]) as u64;
                r[2] = ((r[2] & 18446744073709486335u64) | ((r[14] & 255u64) << 8)) as u64;
                r[2] = ((r[2] & 18446744073692839935u64) | ((r[15] & 255u64) << 16)) as u64;
                r[2] = ((r[2] & 18446744069431361535u64) | ((r[16] & 255u64) << 24)) as u64;
                r[2] = ((r[2] & 18446742978492891135u64) | ((r[17] & 255u64) << 32)) as u64;
                r[2] = ((r[2] & 18446463698244468735u64) | ((r[0] & 255u64) << 40)) as u64;
                r[14] = (r[2] | (r[1] << 48)) as u64;
                r[15] = (file[15]) as u64;
                r[14] = (r[14] | (r[15] << 56)) as u64;
                r[9] = ((r[12] >> 8) | (r[9] << 56)) as u64;
                r[9] = ((r[11]).wrapping_add(r[9])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[10] >> 29) as u64;
                r[10] = ((r[10] & 7u64) | ((r[11] & 2305843009213693951u64) << 3)) as u64;
                r[11] = ((r[14] >> 8) | (r[13] << 56)) as u64;
                r[10] = (r[10] ^ r[9]) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[8] = (r[11] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11]).rotate_right(8)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (r[11] ^ 1u64) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (r[11] ^ 2u64) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (r[11] ^ 3u64) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (r[11] ^ 4u64) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (5u32) as u64;
                r[12] = (r[11] ^ r[12]) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (r[11] ^ 6u64) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (r[11] ^ 7u64) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (r[11] ^ 8u64) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (9u32) as u64;
                r[12] = (r[11] ^ r[12]) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (10u32) as u64;
                r[12] = (r[11] ^ r[12]) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (11u32) as u64;
                r[12] = (r[11] ^ r[12]) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (r[11] ^ 12u64) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (13u32) as u64;
                r[12] = (r[11] ^ r[12]) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (r[11] ^ 14u64) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (r[11] ^ 15u64) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (r[11] ^ 16u64) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (17u32) as u64;
                r[12] = (r[11] ^ r[12]) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (18u32) as u64;
                r[12] = (r[11] ^ r[12]) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (19u32) as u64;
                r[12] = (r[11] ^ r[12]) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (20u32) as u64;
                r[12] = (r[11] ^ r[12]) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (21u32) as u64;
                r[12] = (r[11] ^ r[12]) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (22u32) as u64;
                r[12] = (r[11] ^ r[12]) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (23u32) as u64;
                r[12] = (r[11] ^ r[12]) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (r[11] ^ 24u64) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (25u32) as u64;
                r[12] = (r[11] ^ r[12]) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (26u32) as u64;
                r[12] = (r[11] ^ r[12]) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (27u32) as u64;
                r[12] = (r[11] ^ r[12]) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (r[11] ^ 28u64) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[12] = (29u32) as u64;
                r[12] = (r[11] ^ r[12]) as u64;
                r[8] = (r[12] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[9] = (r[9] ^ r[8]) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                r[11] = ((r[11] >> 8) | (r[12] << 56)) as u64;
                r[11] = ((r[11]).wrapping_add(r[8])) as u64;
                r[8] = (r[11] ^ (r[8]).rotate_right(61)) as u64;
                r[9] = ((r[9]).rotate_right(8)) as u64;
                r[9] = ((r[9]).wrapping_add(r[10])) as u64;
                r[8] = (r[8] ^ r[9]) as u64;
                r[9] = (r[8] ^ 30u64) as u64;
                r[10] = (r[9] ^ (r[10]).rotate_right(61)) as u64;
                output[0] = (r[10] as u32) as u8;
                r[11] = (r[10] >> 8) as u64;
                output[1] = (r[11] as u32) as u8;
                r[11] = (r[10] >> 16) as u64;
                output[2] = (r[11] as u32) as u8;
                r[11] = (r[10] >> 24) as u64;
                output[3] = (r[11] as u32) as u8;
                r[11] = (r[10] >> 32) as u64;
                output[4] = (r[11] as u32) as u8;
                r[11] = (r[10] >> 40) as u64;
                output[5] = (r[11] as u32) as u8;
                r[11] = (r[10] >> 48) as u64;
                output[6] = (r[11] as u32) as u8;
                r[10] = (r[10] >> 56) as u64;
                output[7] = (r[10] as u32) as u8;
                output[8] = (r[9] as u32) as u8;
                r[9] = (r[8] >> 8) as u64;
                output[9] = (r[9] as u32) as u8;
                r[9] = (r[8] >> 16) as u64;
                output[10] = (r[9] as u32) as u8;
                r[9] = (r[8] >> 24) as u64;
                output[11] = (r[9] as u32) as u8;
                r[9] = (r[8] >> 32) as u64;
                output[12] = (r[9] as u32) as u8;
                r[9] = (r[8] >> 40) as u64;
                output[13] = (r[9] as u32) as u8;
                r[9] = (r[8] >> 48) as u64;
                output[14] = (r[9] as u32) as u8;
                r[8] = (r[8] >> 56) as u64;
                output[15] = (r[8] as u32) as u8;
                return output;
            }
            0x102f373d0 => {
                r[23] = ((r[8] as u32).wrapping_sub((r[25] as u32))) as u64;
                r[8] = ((r[23] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(132u32)) as u64;
                r[8] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[21] = ((r[8] as u32) ^ (r[21] as u32)) as u64;
                r[8] = (9446u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (19432u32 << 16)) as u64;
                r[0] = ((r[21] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[21]) as u64;
                r[2] = (r[23]) as u64;
                r[3] = (r[22]) as u64;
                r[4] = (16723u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (8665u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[0] as u32).wrapping_add((r[25] as u32))) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(168u32)) as u64;
                r[9] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[23] as u32))) as u64;
                r[10] = ((r[9] as u32) ^ (r[21] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[10] as u32).rotate_right(12)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[11] = ((r[9] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(136u32)) as u64;
                r[11] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[10] as u32).rotate_right(26)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[19] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[21] = ((r[9] as u32).wrapping_add((r[19] as u32))) as u64;
                r[23] = ((r[21] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = (48527u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (65115u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[21]) as u64;
                r[3] = (r[22]) as u64;
                r[4] = (64222u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (38070u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32) ^ (r[0] as u32)) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(50u32)) as u64;
                r[9] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[21] = ((r[21] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[23] as u32) ^ (r[22] as u32)) as u64;
                block = if ((r[21] as u32) & (1 << 6)) == 0 {
                    0x102f349a4
                } else {
                    0x102f37490
                };
                continue;
            }
            0x102f37490 => {
                r[9] = ((r[9] as u32) ^ (r[22] as u32)) as u64;
                r[10] = (45220u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (22685u32 << 16)) as u64;
                r[10] = ((r[9] as u32).wrapping_mul((r[10] as u32))) as u64;
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[10] = ((r[8] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(333u32)) as u64;
                r[10] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[22] as u32))) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[9] as u32).rotate_right(6)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[8] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(129u32)) as u64;
                r[11] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[9] as u32).rotate_right(16)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[19] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[19] as u32).rotate_right(17)) as u64;
                r[22] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[23] = ((r[22] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = (4854u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (33776u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (14979u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (28498u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[9] = ((r[19] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[8] = ((r[9] as u32).rotate_right(28)) as u64;
                r[10] = (4294954068u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[23] as u32).wrapping_add(1187u32)) as u64;
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[10] = ((r[22] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = ((r[23] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = (11854u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (6444u32 << 16)) as u64;
                r[22] = ((r[8] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[21] as u32)) as u64;
                block = if ((r[22] as u32) & (1 << 14)) == 0 {
                    0x102f349a8
                } else {
                    0x102f37548
                };
                continue;
            }
            0x102f37548 => {
                r[10] = ((r[8] as u32).wrapping_add((r[21] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[9] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(403u32)) as u64;
                r[10] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[8] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[19] = ((r[8] as u32).wrapping_add((r[21] as u32))) as u64;
                r[21] = ((r[19] as u32) ^ (r[9] as u32)) as u64;
                r[23] = ((r[21] as u32) ^ (r[8] as u32)) as u64;
                r[8] = (55070u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (45991u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[21]) as u64;
                r[3] = (r[22]) as u64;
                r[4] = (61768u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (11722u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32).wrapping_add((r[0] as u32))) as u64;
                r[9] = ((r[21] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[9] as u32).rotate_right(12)) as u64;
                r[10] = ((r[23] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[11] = (4294953330u32) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[8] as u32).wrapping_sub(2081u32)) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[8] = ((r[11] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(298u32)) as u64;
                r[8] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[21] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[22] as u32)) as u64;
                block = if ((r[21] as u32) & (1 << 4)) != 0 {
                    0x102f349ac
                } else {
                    0x102f375e0
                };
                continue;
            }
            0x102f375e0 => {
                block = 0x102f34a3c;
                continue;
            }
            0x102f375e4 => {
                r[9] = (64991u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (31728u32 << 16)) as u64;
                r[23] = ((r[21] as u32)
                    .wrapping_mul((r[9] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[8] = (37098u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (21461u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[21]) as u64;
                r[3] = (r[22]) as u64;
                r[4] = (4915u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (42991u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[21] as u32))) as u64;
                r[10] = ((r[9] as u32).rotate_right(13)) as u64;
                r[11] = ((r[8] as u32).rotate_right(28)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[23] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(147u32)) as u64;
                r[11] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[19] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[21] = ((r[9] as u32) ^ (r[19] as u32)) as u64;
                r[8] = ((r[10] as u32) ^ (r[22] as u32)) as u64;
                block = if ((r[21] as u32) & (1 << 13)) == 0 {
                    0x102f36350
                } else {
                    0x102f37648
                };
                continue;
            }
            0x102f37648 => {
                r[8] = ((r[22] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = (45068u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (62816u32 << 16)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[22] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[19] as u32))) as u64;
                r[10] = ((r[9] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(460u32)) as u64;
                r[10] =
                    (TABLE[((r[28] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[22] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = (45397u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (54998u32 << 16)) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(21)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(20)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub(3088u32)) as u64;
                r[13] = (32011u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (54998u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[8] as u32).rotate_right(31)) as u64;
                r[12] = (4872u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_sub(3640u32)) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[19] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[22] = ((r[19] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[22] as u32).rotate_right(28)) as u64;
                r[10] = ((r[19] as u32).rotate_right(10)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[23] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = (51025u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (44781u32 << 16)) as u64;
                r[0] = ((r[23] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = (r[23]) as u64;
                r[2] = (r[22]) as u64;
                r[3] = (r[21]) as u64;
                r[4] = (21209u32) as u64;
                r[4] = (((r[4] as u32) & 65535u32) | (33419u32 << 16)) as u64;
                r[0] = process(
                    r[0] as u32,
                    r[1] as u32,
                    r[2] as u32,
                    r[3] as u32,
                    r[4] as u32,
                ) as u64;
                r[8] = ((r[19] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[9] = ((r[22] as u32) ^ (r[8] as u32)) as u64;
                r[10] = ((r[23] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = (1118u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (53605u32 << 16)) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = (25143u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (62542u32 << 16)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[19] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[19] as u32).rotate_right(7)) as u64;
                r[22] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[21] as u32)) as u64;
                block = if ((r[22] as u32) & (1 << 4)) != 0 {
                    0x102f36354
                } else {
                    0x102f37740
                };
                continue;
            }
            0x102f37740 => {
                block = 0x102f36394;
                continue;
            }
            _ => unreachable!("invalid PlayPlay block"),
        }
    }
}
fn process(a0: u32, a1: u32, a2: u32, a3: u32, a4: u32) -> u32 {
    let mut r = [0u64; 32];
    r[0] = a0 as u64;
    r[1] = a1 as u64;
    r[2] = a2 as u64;
    r[3] = a3 as u64;
    r[4] = a4 as u64;
    let mut block = [
        0x102f3776cu64,
        0x102f37b7cu64,
        0x102f37dccu64,
        0x102f38030u64,
        0x102f3827cu64,
        0x102f384b0u64,
        0x102f3871cu64,
        0x102f3890cu64,
        0x102f38b7cu64,
        0x102f38de0u64,
        0x102f38fecu64,
        0x102f3925cu64,
        0x102f394a0u64,
        0x102f396b8u64,
        0x102f39940u64,
        0x102f39bb8u64,
        0x102f39e30u64,
        0x102f3a030u64,
        0x102f3a094u64,
        0x102f3a328u64,
        0x102f3a574u64,
        0x102f3a774u64,
        0x102f3a9bcu64,
        0x102f3ac28u64,
        0x102f3ae08u64,
        0x102f3b03cu64,
        0x102f3b298u64,
        0x102f3b4e0u64,
        0x102f3b768u64,
        0x102f3b954u64,
        0x102f3bbc0u64,
        0x102f3bdb0u64,
        0x102f3bf68u64,
        0x102f3c228u64,
        0x102f3c4b0u64,
        0x102f3c6d0u64,
        0x102f3c99cu64,
        0x102f3cc18u64,
        0x102f3cec8u64,
        0x102f3d120u64,
        0x102f3d38cu64,
        0x102f3d544u64,
        0x102f3d7b8u64,
        0x102f3da88u64,
        0x102f3dd38u64,
        0x102f3dfb0u64,
        0x102f3e250u64,
        0x102f3e344u64,
        0x102f3e5a4u64,
        0x102f3e814u64,
        0x102f3ea5cu64,
        0x102f3ec60u64,
        0x102f3ee7cu64,
        0x102f3f0a4u64,
        0x102f3f31cu64,
        0x102f3f534u64,
        0x102f3f7fcu64,
        0x102f3fa30u64,
        0x102f3fc48u64,
        0x102f3fec0u64,
        0x102f400a4u64,
        0x102f40294u64,
        0x102f4050cu64,
        0x102f379a0u64,
    ][(a0 & 63) as usize];
    let mut zero = false;
    let mut carry = false;
    loop {
        match block {
            0x102f3776c => {
                block = if ((r[2] as u32) & (1 << 21)) == 0 {
                    0x102f3781c
                } else {
                    0x102f37770
                };
                continue;
            }
            0x102f37770 => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[3] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(378u32)) as u64;
                r[10] = (4360458240u64) as u64;
                r[10] = ((r[10]).wrapping_add(1256u64)) as u64;
                r[9] =
                    (TABLE[((r[10] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[1] as u32)) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[3] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[8] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[12] as u32) ^ (r[13] as u32).rotate_right(13)) as u64;
                r[11] = ((r[8] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(479u32)) as u64;
                r[11] =
                    (TABLE[((r[10] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[9] as u32).rotate_right(6)) as u64;
                r[13] = ((r[11] as u32).rotate_right(3)) as u64;
                r[8] = ((r[13] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(27)) as u64;
                r[13] = ((r[8] as u32).rotate_right(27)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = (39376u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (25436u32 << 16)) as u64;
                r[12] = ((r[9] as u32).wrapping_mul((r[12] as u32))) as u64;
                r[8] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[8] as u32).rotate_right(28)) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(429u32)) as u64;
                r[10] =
                    (TABLE[((r[10] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[1] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[8] = ((r[9] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[3] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[4] = ((r[11] as u32) ^ (r[1] as u32)) as u64;
                block = 0x102f3781c;
            }
            0x102f3781c => {
                r[8] = ((r[1] as u32).rotate_right(30)) as u64;
                r[9] = (4294937819u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = (21062u32) as u64;
                r[9] = ((r[3] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[2] as u32)) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[4] as u32).rotate_right(9)) as u64;
                r[10] = ((r[3] as u32).wrapping_add((r[1] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[3] as u32))) as u64;
                r[11] = ((r[8] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(332u32)) as u64;
                r[12] = (4360458240u64) as u64;
                r[12] = ((r[12]).wrapping_add(1256u64)) as u64;
                r[11] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[4] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(317u32)) as u64;
                r[13] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[13] = (65389u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (52896u32 << 16)) as u64;
                r[11] = ((r[8] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(222u32)) as u64;
                r[13] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (38239u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (58862u32 << 16)) as u64;
                r[10] = ((r[9] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[13] = (50233u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (29042u32 << 16)) as u64;
                r[13] = ((r[8] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(232u32)) as u64;
                r[13] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[13] = (37909u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (1144u32 << 16)) as u64;
                r[13] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[8] as u32).rotate_right(1)) as u64;
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[11] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(435u32)) as u64;
                r[10] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[13] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[12] = (((r[9] as u32) >> 23) & 7u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(1u32)) as u64;
                r[13] = (14108u32) as u64;
                r[14] = (4294956328u32) as u64;
                r[15] = (58993u32) as u64;
                r[15] = (((r[15] as u32) & 65535u32) | (7129u32 << 16)) as u64;
                r[16] = (43836u32) as u64;
                r[16] = (((r[16] as u32) & 65535u32) | (48811u32 << 16)) as u64;
                block = 0x102f37918;
            }
            0x102f37918 => {
                r[11] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[17] = ((r[10] as u32).rotate_right(7)) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[13] as u32))) as u64;
                r[0] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[8] = ((r[0] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[17] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[15] as u32))) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[17] = ((r[11] as u32).wrapping_add((r[16] as u32))) as u64;
                r[10] = ((r[17] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                carry = (r[12] as u32) >= 1u32;
                r[12] = ((r[12] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[12] as u32) == 0;
                block = if !zero { 0x102f37918 } else { 0x102f37954 };
                continue;
            }
            0x102f37954 => {
                r[12] = (((r[8] as u32) >> 22) & 7u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(1u32)) as u64;
                r[13] = (4294959451u32) as u64;
                r[14] = (4294938722u32) as u64;
                block = 0x102f37964;
            }
            0x102f37964 => {
                r[11] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[15] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[15] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32).rotate_right(1)) as u64;
                r[15] = ((r[11] as u32).rotate_right(22)) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[13] as u32))) as u64;
                r[16] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[16] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[15] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                carry = (r[12] as u32) >= 1u32;
                r[12] = ((r[12] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[12] as u32) == 0;
                block = if !zero { 0x102f37964 } else { 0x102f3799c };
                continue;
            }
            0x102f3799c => {
                block = 0x102f3f310;
                continue;
            }
            0x102f379a0 => {
                r[8] = ((r[2] as u32) >> 30) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                block = 0x102f379b0;
            }
            0x102f379b0 => {
                r[10] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[11] = ((r[1] as u32).wrapping_add((r[3] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[3] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(235u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[14] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[12] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(138u32)) as u64;
                r[11] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[1] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[3] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[4] = ((r[1] as u32) ^ (r[10] as u32)) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f379b0 } else { 0x102f379fc };
                continue;
            }
            0x102f379fc => {
                r[9] = ((r[1] as u32).wrapping_add((r[2] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[3] as u32))) as u64;
                r[10] = ((r[1] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[11] = ((r[3] as u32).wrapping_sub((r[4] as u32))) as u64;
                r[12] = ((r[4] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32).rotate_right(16)) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(15)) as u64;
                r[14] = (4294959735u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (18516u32) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(3)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[14] = ((r[10] as u32).rotate_right(5)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[14] = ((r[9] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(247u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[12] = ((r[14] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(211u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(155u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (63716u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (38786u32 << 16)) as u64;
                r[13] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32).rotate_right(31)) as u64;
                r[10] = ((r[9] as u32).rotate_right(10)) as u64;
                r[14] = ((r[13] as u32).rotate_right(21)) as u64;
                r[10] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[14] = ((r[11] as u32).rotate_right(2)) as u64;
                r[10] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(4)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                block = if ((r[9] as u32) & (1 << 11)) != 0 {
                    0x102f37adc
                } else {
                    0x102f37ad8
                };
                continue;
            }
            0x102f37ad8 => {
                block = 0x102f40c00;
                continue;
            }
            0x102f37adc => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = (29137u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (40819u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(471u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32).rotate_right(27)) as u64;
                r[13] = ((r[12] as u32).rotate_right(16)) as u64;
                r[14] = (29921u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (6027u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(14)) as u64;
                r[11] = ((r[11] as u32) ^ (r[14] as u32)) as u64;
                r[14] = ((r[11] as u32).rotate_right(21)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[13] = (61910u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (30179u32 << 16)) as u64;
                r[10] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32).rotate_right(8)) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32).rotate_right(22)) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(78u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = (40611u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (11147u32 << 16)) as u64;
                block = 0x102f40098;
                continue;
            }
            0x102f37b7c => {
                r[9] = ((r[1] as u32).wrapping_sub((r[2] as u32))) as u64;
                r[8] = ((r[2] as u32) ^ (r[3] as u32).rotate_right(5)) as u64;
                r[10] = (50992u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (52531u32 << 16)) as u64;
                r[10] = ((r[4] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[3] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[4] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                block = if ((r[8] as u32) & (1 << 10)) == 0 {
                    0x102f37c24
                } else {
                    0x102f37b9c
                };
                continue;
            }
            0x102f37b9c => {
                r[11] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[10] as u32).rotate_right(8)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(67u32)) as u64;
                r[14] = (4360458240u64) as u64;
                r[14] = ((r[14]).wrapping_add(1256u64)) as u64;
                r[13] =
                    (TABLE[((r[14] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (58008u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (2754u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = (7528u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (62781u32 << 16)) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[9] as u32).rotate_right(31)) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = (49731u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (15973u32 << 16)) as u64;
                r[10] = ((r[9] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[12] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(447u32)) as u64;
                r[9] =
                    (TABLE[((r[14] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f37c24;
            }
            0x102f37c24 => {
                r[8] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(3)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (16942u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (16136u32 << 16)) as u64;
                r[10] = ((r[11] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(30)) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = (4294960344u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (25288u32) as u64;
                r[13] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(12)) as u64;
                r[13] = (7983u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294944550u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(29)) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[8] as u32).rotate_right(22)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(26)) as u64;
                r[13] = (4294953076u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (24573u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[10] as u32).rotate_right(15)) as u64;
                r[13] = ((r[11] as u32).rotate_right(2)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(5)) as u64;
                r[13] = ((r[8] as u32).rotate_right(16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(15)) as u64;
                r[13] = (4999u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294951561u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(6)) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(18)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = (43612u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (57153u32 << 16)) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(9)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(323u32)) as u64;
                r[14] = (4360458240u64) as u64;
                r[14] = ((r[14]).wrapping_add(1256u64)) as u64;
                r[13] =
                    (TABLE[((r[14] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = (62359u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (8393u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(267u32)) as u64;
                r[12] =
                    (TABLE[((r[14] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[9] as u32).rotate_right(1)) as u64;
                r[12] = ((r[10] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(491u32)) as u64;
                r[12] =
                    (TABLE[((r[14] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[13] = ((r[11] as u32).rotate_right(30)) as u64;
                r[14] = ((r[8] as u32).rotate_right(19)) as u64;
                r[9] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                block = 0x102f3c220;
                continue;
            }
            0x102f37dcc => {
                block = if ((r[2] as u32) & (1 << 19)) == 0 {
                    0x102f37e50
                } else {
                    0x102f37dd0
                };
                continue;
            }
            0x102f37dd0 => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[3] as u32).rotate_right(4)) as u64;
                r[10] = ((r[8] as u32).rotate_right(20)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[1] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[3] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[9] as u32).rotate_right(13)) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(310u32)) as u64;
                r[12] = (4360458240u64) as u64;
                r[12] = ((r[12]).wrapping_add(1256u64)) as u64;
                r[11] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[8] as u32).rotate_right(2)) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(91u32)) as u64;
                r[11] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[1] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[8] as u32).rotate_right(14)) as u64;
                r[11] = (4294943363u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (21676u32) as u64;
                r[11] = ((r[1] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[3] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[4] = ((r[8] as u32).wrapping_add((r[1] as u32))) as u64;
                block = 0x102f37e50;
            }
            0x102f37e50 => {
                r[8] = (((r[1] as u32) >> 27) & 7u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[10] = (9892u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (13277u32 << 16)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                block = 0x102f37e68;
            }
            0x102f37e68 => {
                r[11] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[12] = ((r[3] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[2] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(7)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[3] as u32))) as u64;
                r[14] = ((r[12] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(420u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[14] = ((r[13] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(365u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[12] = ((r[14] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[11] as u32) ^ (r[13] as u32)) as u64;
                r[2] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[3] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[4] = ((r[11] as u32) ^ (r[2] as u32).rotate_right(17)) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f37e68 } else { 0x102f37ec4 };
                continue;
            }
            0x102f37ec4 => {
                r[9] = (((r[2] as u32) >> 21) & 7u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(1u32)) as u64;
                r[10] = (63431u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (5272u32 << 16)) as u64;
                r[11] = (49693u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (7228u32 << 16)) as u64;
                r[12] = (44410u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (48340u32 << 16)) as u64;
                block = 0x102f37ee4;
            }
            0x102f37ee4 => {
                r[13] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[14] = ((r[3] as u32).rotate_right(27)) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[1] as u32))) as u64;
                r[15] = ((r[13] as u32) ^ (r[3] as u32)) as u64;
                r[13] = ((r[15] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[15] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[14] = ((r[15] as u32) ^ (r[14] as u32)) as u64;
                r[16] = ((r[14] as u32).rotate_right(22)) as u64;
                r[13] = ((r[16] as u32).wrapping_add((r[13] as u32))) as u64;
                r[16] = ((r[15] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(370u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[14] = ((r[14] as u32) ^ (r[16] as u32)) as u64;
                r[16] = ((r[13] as u32).wrapping_mul((r[10] as u32))) as u64;
                r[15] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[16] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[14] = ((r[16] as u32) ^ (r[14] as u32)) as u64;
                r[16] = ((r[13] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(254u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[15] = ((r[15] as u32) ^ (r[16] as u32)) as u64;
                r[16] = ((r[14] as u32).wrapping_add((r[15] as u32))) as u64;
                r[13] = ((r[16] as u32) ^ (r[13] as u32)) as u64;
                r[16] = ((r[15] as u32).rotate_right(14)) as u64;
                r[17] = ((r[13] as u32).rotate_right(3)) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[16] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[17] as u32))) as u64;
                r[16] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[17] = ((r[14] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(71u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[15] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[1] = ((r[14] as u32) ^ (r[15] as u32)) as u64;
                r[3] = ((r[15] as u32) ^ (r[13] as u32)) as u64;
                r[4] = ((r[1] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[13] as u32))) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f37ee4 } else { 0x102f37f88 };
                continue;
            }
            0x102f37f88 => {
                block = if ((r[1] as u32) & (1 << 20)) == 0 {
                    0x102f396b0
                } else {
                    0x102f37f8c
                };
                continue;
            }
            0x102f37f8c => {
                r[9] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[10] = ((r[3] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(173u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[2] as u32))) as u64;
                r[11] = (48894u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (43487u32 << 16)) as u64;
                r[11] = ((r[9] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[3] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(8)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[12] as u32).rotate_right(19)) as u64;
                r[14] = ((r[9] as u32).rotate_right(30)) as u64;
                r[12] = ((r[14] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(17)) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(11)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(214u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[8] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = (40278u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (53873u32 << 16)) as u64;
                r[10] = ((r[9] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[2] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = (25122u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (30019u32 << 16)) as u64;
                r[8] = ((r[9] as u32).wrapping_mul((r[8] as u32))) as u64;
                r[3] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[4] = ((r[2] as u32).wrapping_add((r[9] as u32))) as u64;
                block = 0x102f396b0;
                continue;
            }
            0x102f38030 => {
                r[8] = ((r[3] as u32).rotate_right(2)) as u64;
                r[9] = ((r[1] as u32) ^ (r[2] as u32).rotate_right(23)) as u64;
                r[10] = ((r[4] as u32).rotate_right(22)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[2] as u32))) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[3] as u32).wrapping_sub((r[4] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[4] as u32))) as u64;
                r[8] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[8] as u32).wrapping_add(153u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = (58606u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (1133u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = (19254u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (26764u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(244u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(7)) as u64;
                r[14] = ((r[12] as u32).rotate_right(14)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[9] as u32).rotate_right(10)) as u64;
                r[14] = ((r[10] as u32).rotate_right(11)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(15)) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(12)) as u64;
                r[14] = ((r[9] as u32).rotate_right(13)) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[13] = (65029u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (55547u32 << 16)) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[14] as u32).wrapping_add((r[12] as u32))) as u64;
                r[15] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[14] = ((r[12] as u32).rotate_right(27)) as u64;
                r[16] = ((r[15] as u32).rotate_right(24)) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[16] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[15] as u32))) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[13] as u32).rotate_right(4)) as u64;
                r[11] = ((r[12] as u32).rotate_right(4)) as u64;
                r[14] = (9009u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (17475u32) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[14] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(8)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = (57923u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (29135u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(109u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = (32677u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (59283u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(31)) as u64;
                r[14] = ((r[12] as u32).rotate_right(24)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(6)) as u64;
                r[14] = (4294958745u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294947036u32) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(21)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(21)) as u64;
                r[14] = ((r[12] as u32).rotate_right(8)) as u64;
                r[10] = ((r[14] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(11)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[14] = (4378u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[10] as u32).wrapping_sub(2200u32)) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32).rotate_right(13)) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = (64298u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (29821u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(95u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = (48970u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (49711u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32).rotate_right(2)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[11] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3827c => {
                r[8] = (((r[2] as u32) >> 17) & 7u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[10] = (19718u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (47634u32 << 16)) as u64;
                r[11] = (7432u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (11935u32 << 16)) as u64;
                r[12] = (35883u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (15505u32 << 16)) as u64;
                r[13] = (4294948549u32) as u64;
                r[14] = (4294957092u32) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                block = 0x102f382ac;
            }
            0x102f382ac => {
                r[15] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[16] = ((r[1] as u32).wrapping_add((r[3] as u32))) as u64;
                r[17] = ((r[15] as u32).rotate_right(28)) as u64;
                r[0] = ((r[16] as u32).rotate_right(10)) as u64;
                r[0] = ((r[3] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[17] = ((r[0] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[0] = ((r[16] as u32).wrapping_mul((r[10] as u32))) as u64;
                r[15] = ((r[0] as u32) ^ (r[15] as u32)) as u64;
                r[16] = ((r[17] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[16] as u32))) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[15] as u32))) as u64;
                r[0] = ((r[16] as u32) & 255u32) as u64;
                r[0] = ((r[0] as u32).wrapping_add(506u32)) as u64;
                r[0] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[0] as u32) as u64) as usize]) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[0] as u32))) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[15] as u32))) as u64;
                r[16] = ((r[17] as u32) ^ (r[16] as u32)) as u64;
                r[17] = ((r[16] as u32).wrapping_add((r[17] as u32))) as u64;
                r[0] = ((r[16] as u32).wrapping_mul((r[12] as u32))) as u64;
                r[15] = ((r[0] as u32) ^ (r[15] as u32)) as u64;
                r[0] = ((r[15] as u32).rotate_right(18)) as u64;
                r[1] = ((r[17] as u32).wrapping_add((r[16] as u32))) as u64;
                r[16] = ((r[0] as u32).wrapping_add((r[13] as u32))) as u64;
                r[0] = ((r[1] as u32).wrapping_add((r[14] as u32))) as u64;
                r[17] = ((r[0] as u32) ^ (r[17] as u32)) as u64;
                r[0] = ((r[1] as u32).rotate_right(6)) as u64;
                r[3] = ((r[17] as u32) ^ (r[16] as u32)) as u64;
                r[16] = ((r[3] as u32).rotate_right(17)) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[0] as u32))) as u64;
                r[4] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f382ac } else { 0x102f38328 };
                continue;
            }
            0x102f38328 => {
                block = if ((r[1] as u32) & (1 << 27)) == 0 {
                    0x102f38354
                } else {
                    0x102f3832c
                };
                continue;
            }
            0x102f3832c => {
                r[9] = ((r[3] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(254u32)) as u64;
                r[9] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[10] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[2] = ((r[9] as u32).wrapping_add((r[2] as u32))) as u64;
                r[9] = ((r[3] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = (23725u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (2363u32 << 16)) as u64;
                r[3] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[4] = ((r[10] as u32).wrapping_sub((r[2] as u32))) as u64;
                block = 0x102f38354;
            }
            0x102f38354 => {
                r[9] = (((r[2] as u32) >> 19) & 7u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(1u32)) as u64;
                r[10] = (6254u32) as u64;
                r[11] = (4294952864u32) as u64;
                r[12] = (62034u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (43152u32 << 16)) as u64;
                block = 0x102f3836c;
            }
            0x102f3836c => {
                r[13] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[14] = ((r[1] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[15] = ((r[3] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[14] = ((r[14] as u32).rotate_right(17)) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[1] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[16] = ((r[14] as u32).rotate_right(29)) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[10] as u32))) as u64;
                r[17] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[15] = ((r[17] as u32) ^ (r[15] as u32)) as u64;
                r[15] = ((r[15] as u32) ^ (r[16] as u32)) as u64;
                r[14] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[16] = ((r[15] as u32).rotate_right(12)) as u64;
                r[17] = ((r[14] as u32).rotate_right(20)) as u64;
                r[13] = ((r[17] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[16] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[16] = ((r[15] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(302u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[1] = ((r[13] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[13] = ((r[15] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[3] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[4] = ((r[14] as u32).wrapping_sub((r[1] as u32))) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f3836c } else { 0x102f383d8 };
                continue;
            }
            0x102f383d8 => {
                r[9] = ((r[2] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[10] = ((r[3] as u32) ^ (r[1] as u32)) as u64;
                r[11] = ((r[4] as u32).rotate_right(26)) as u64;
                r[11] = ((r[3] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(244u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[12] = ((r[4] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(195u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(160u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[14] = ((r[9] as u32).rotate_right(7)) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(19)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[14] as u32) ^ (r[9] as u32)) as u64;
                r[13] = (7213u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (763u32 << 16)) as u64;
                r[9] = ((r[10] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = (19374u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (62260u32 << 16)) as u64;
                r[11] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(156u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(201u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = (43826u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (14066u32 << 16)) as u64;
                r[13] = ((r[9] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                block = 0x102f40c04;
                continue;
            }
            0x102f384b0 => {
                r[8] = ((r[3] as u32).rotate_right(13)) as u64;
                r[10] = ((r[1] as u32).wrapping_sub((r[2] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[2] as u32))) as u64;
                r[9] = (6788u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (48682u32 << 16)) as u64;
                r[11] = ((r[3] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[11] as u32).wrapping_sub((r[4] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[4] as u32))) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[14] = ((r[9] as u32).wrapping_add(475u32)) as u64;
                r[9] = (4360458240u64) as u64;
                r[9] = ((r[9]).wrapping_add(1256u64)) as u64;
                r[14] =
                    (TABLE[((r[9] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[14] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(28)) as u64;
                r[8] = ((r[13] as u32).wrapping_add((r[8] as u32))) as u64;
                r[13] = (52871u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (42405u32 << 16)) as u64;
                r[10] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32).rotate_right(4)) as u64;
                r[13] = ((r[8] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(49u32)) as u64;
                r[13] =
                    (TABLE[((r[9] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[8] = ((r[11] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(176u32)) as u64;
                r[8] = (TABLE[((r[9] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[15] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[13] as u32).rotate_right(18)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[14] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[12] = ((r[8] as u32) ^ (r[15] as u32)) as u64;
                r[13] = (((r[10] as u32) >> 26) & 7u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(1u32)) as u64;
                r[14] = (31412u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (39906u32 << 16)) as u64;
                block = 0x102f3856c;
            }
            0x102f3856c => {
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[15] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[16] = ((r[12] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(95u32)) as u64;
                r[16] =
                    (TABLE[((r[9] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_mul((r[14] as u32))) as u64;
                r[12] = ((r[15] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[15] = ((r[8] as u32).rotate_right(8)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[15] as u32))) as u64;
                carry = (r[13] as u32) >= 1u32;
                r[13] = ((r[13] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[13] as u32) == 0;
                block = if !zero { 0x102f3856c } else { 0x102f385a8 };
                continue;
            }
            0x102f385a8 => {
                r[13] = ((r[8] as u32).rotate_right(5)) as u64;
                r[14] = ((r[11] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(455u32)) as u64;
                r[14] =
                    (TABLE[((r[9] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(69u32)) as u64;
                r[13] =
                    (TABLE[((r[9] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(7)) as u64;
                r[14] = ((r[10] as u32).rotate_right(22)) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(451u32)) as u64;
                r[13] =
                    (TABLE[((r[9] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[13] = (33495u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (2110u32 << 16)) as u64;
                r[17] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[0] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[17] as u32).rotate_right(18)) as u64;
                r[8] = ((r[8] as u32).wrapping_add(3777u32)) as u64;
                r[11] = (4294961319u32) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[1] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[10] as u32) >> 31) as u64;
                r[11] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[12] = (29013u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (36774u32 << 16)) as u64;
                r[13] = (13857u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (12920u32 << 16)) as u64;
                r[14] = (54249u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (15913u32 << 16)) as u64;
                r[15] = (26025u32) as u64;
                r[16] = (4294950994u32) as u64;
                block = 0x102f38674;
            }
            0x102f38674 => {
                r[8] = ((r[1] as u32) ^ (r[10] as u32)) as u64;
                r[1] = ((r[0] as u32).rotate_right(2)) as u64;
                r[17] = ((r[1] as u32).wrapping_add((r[17] as u32))) as u64;
                r[1] = ((r[0] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[2] = ((r[17] as u32).wrapping_mul((r[12] as u32))) as u64;
                r[8] = ((r[2] as u32).wrapping_add((r[8] as u32))) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[0] as u32))) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[2] as u32))) as u64;
                r[0] = ((r[8] as u32) & 255u32) as u64;
                r[0] = ((r[0] as u32).wrapping_add(460u32)) as u64;
                r[0] = (TABLE[((r[9] - 4360459496u64) / 4 + (r[0] as u32) as u64) as usize]) as u64;
                r[0] = ((r[1] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[1] = ((r[17] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[1] as u32) ^ (r[8] as u32)) as u64;
                r[17] = ((r[0] as u32).wrapping_add((r[17] as u32))) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[14] as u32))) as u64;
                r[1] = ((r[17] as u32) & 255u32) as u64;
                r[1] = ((r[1] as u32).wrapping_add(233u32)) as u64;
                r[1] = (TABLE[((r[9] - 4360459496u64) / 4 + (r[1] as u32) as u64) as usize]) as u64;
                r[0] = ((r[8] as u32).wrapping_add((r[0] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[1] as u32)) as u64;
                r[1] = ((r[17] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[2] = ((r[8] as u32).rotate_right(24)) as u64;
                r[0] = ((r[2] as u32).wrapping_add((r[0] as u32))) as u64;
                r[1] = ((r[1] as u32).rotate_right(3)) as u64;
                r[3] = ((r[0] as u32).rotate_right(24)) as u64;
                r[1] = ((r[3] as u32).wrapping_add((r[1] as u32))) as u64;
                r[1] = ((r[1] as u32) ^ (r[8] as u32)) as u64;
                r[17] = ((r[2] as u32).wrapping_add((r[17] as u32))) as u64;
                r[8] = ((r[0] as u32) ^ (r[1] as u32).rotate_right(12)) as u64;
                r[0] = ((r[1] as u32).wrapping_add((r[17] as u32))) as u64;
                r[1] = ((r[8] as u32).rotate_right(27)) as u64;
                r[1] = ((r[1] as u32).wrapping_add((r[15] as u32))) as u64;
                r[2] = ((r[0] as u32).wrapping_add((r[16] as u32))) as u64;
                r[1] = ((r[1] as u32) ^ (r[2] as u32)) as u64;
                r[17] = ((r[1] as u32).wrapping_add((r[17] as u32))) as u64;
                r[1] = ((r[17] as u32).wrapping_add((r[0] as u32))) as u64;
                r[0] = ((r[1] as u32) ^ (r[8] as u32)) as u64;
                carry = (r[11] as u32) >= 1u32;
                r[11] = ((r[11] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[11] as u32) == 0;
                block = if !zero { 0x102f38674 } else { 0x102f38714 };
                continue;
            }
            0x102f38714 => {
                r[9] = ((r[17] as u32) ^ (r[10] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3871c => {
                r[8] = (((r[2] as u32) >> 2) & 7u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[10] = (58246u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (3784u32 << 16)) as u64;
                r[11] = (30085u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (33653u32 << 16)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[12] = (41232u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (43879u32 << 16)) as u64;
                r[13] = (4185u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (39648u32 << 16)) as u64;
                block = 0x102f3874c;
            }
            0x102f3874c => {
                r[14] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[15] = ((r[3] as u32).wrapping_add((r[10] as u32))) as u64;
                r[15] = ((r[15] as u32) ^ (r[1] as u32)) as u64;
                r[16] = ((r[3] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[14] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[17] = ((r[16] as u32).rotate_right(15)) as u64;
                r[0] = ((r[14] as u32).rotate_right(4)) as u64;
                r[15] = ((r[17] as u32).wrapping_add((r[15] as u32))) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[17] = ((r[15] as u32).rotate_right(4)) as u64;
                r[0] = ((r[16] as u32).rotate_right(2)) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[17] = ((r[16] as u32).wrapping_mul((r[11] as u32))) as u64;
                r[15] = ((r[17] as u32) ^ (r[15] as u32)) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[17] = ((r[15] as u32).rotate_right(24)) as u64;
                r[0] = ((r[16] as u32).rotate_right(14)) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[17] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[0] as u32))) as u64;
                r[17] = ((r[16] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(382u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[15] = ((r[15] as u32) ^ (r[17] as u32)) as u64;
                r[17] = ((r[14] as u32).wrapping_add((r[12] as u32))) as u64;
                r[16] = ((r[17] as u32) ^ (r[16] as u32)) as u64;
                r[14] = ((r[14] as u32) ^ (r[15] as u32)) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[17] = ((r[15] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = ((r[17] as u32) ^ (r[14] as u32)) as u64;
                r[1] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                r[3] = ((r[14] as u32).wrapping_add((r[16] as u32))) as u64;
                r[15] = ((r[1] as u32).rotate_right(5)) as u64;
                r[4] = ((r[14] as u32).wrapping_sub((r[15] as u32))) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f3874c } else { 0x102f387e0 };
                continue;
            }
            0x102f387e0 => {
                r[9] = ((r[2] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[10] = ((r[3] as u32) ^ (r[1] as u32)) as u64;
                r[11] = ((r[4] as u32).rotate_right(9)) as u64;
                r[11] = ((r[3] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(30)) as u64;
                r[13] = (4294938049u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (14549u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[4] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = (33676u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (26575u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(27)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[14] = ((r[11] as u32).rotate_right(31)) as u64;
                r[14] = ((r[10] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(276u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[13] = ((r[10] as u32).rotate_right(15)) as u64;
                r[15] = ((r[9] as u32).rotate_right(21)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(240u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[10] as u32).rotate_right(27)) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(18)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = (58605u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (54562u32 << 16)) as u64;
                r[12] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[13] = (21758u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (42645u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[13] = (5392u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (16924u32 << 16)) as u64;
                r[9] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(281u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = (15289u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (27121u32 << 16)) as u64;
                r[10] = ((r[9] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[12] = (42440u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (21155u32 << 16)) as u64;
                r[8] = ((r[11] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                block = 0x102f3c220;
                continue;
            }
            0x102f3890c => {
                r[8] = ((r[2] as u32) & 255u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(105u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[9] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[1] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[3] as u32).rotate_right(9)) as u64;
                r[11] = (20624u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (31384u32) as u64;
                r[11] = ((r[4] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[2] as u32)) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[4] as u32) ^ (r[3] as u32)) as u64;
                r[12] = ((r[9] as u32).rotate_right(31)) as u64;
                r[13] = ((r[4] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = (((r[10] as u32) >> 14) & 7u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(1u32)) as u64;
                r[14] = (39025u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (54044u32 << 16)) as u64;
                block = 0x102f3895c;
            }
            0x102f3895c => {
                r[15] = ((r[11] as u32).rotate_right(18)) as u64;
                r[13] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[15] = ((r[13] as u32).rotate_right(31)) as u64;
                r[16] = ((r[9] as u32).rotate_right(8)) as u64;
                r[15] = ((r[16] as u32).wrapping_add((r[15] as u32))) as u64;
                r[11] = ((r[15] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[15] = ((r[13] as u32) & 255u32) as u64;
                r[15] = ((r[15] as u32).wrapping_add(26u32)) as u64;
                r[15] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[15] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[15] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[15] as u32) ^ (r[13] as u32)) as u64;
                carry = (r[12] as u32) >= 1u32;
                r[12] = ((r[12] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[12] as u32) == 0;
                block = if !zero { 0x102f3895c } else { 0x102f389a0 };
                continue;
            }
            0x102f389a0 => {
                r[12] = ((r[11] as u32).rotate_right(2)) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[13] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(117u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = (4810u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (40024u32 << 16)) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[9] as u32).rotate_right(26)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(81u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(208u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = (3467u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (12292u32 << 16)) as u64;
                r[11] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(31)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[13] = (7599u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (6759u32 << 16)) as u64;
                r[9] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(9)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (33452u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (34917u32 << 16)) as u64;
                r[13] = ((r[12] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[14] = ((r[9] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(461u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[15] = ((r[11] as u32).rotate_right(27)) as u64;
                r[9] = ((r[15] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[13] as u32).rotate_right(6)) as u64;
                r[15] = ((r[10] as u32).rotate_right(23)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(31)) as u64;
                r[13] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[13] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(299u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[14] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[15] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = (4294967288u32) as u64;
                r[10] = ((r[10] as u32) | !((r[9] as u32) >> 28)) as u64;
                r[11] = (27055u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (54686u32 << 16)) as u64;
                r[12] = (20443u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (40254u32 << 16)) as u64;
                block = 0x102f38ad0;
            }
            0x102f38ad0 => {
                r[15] = ((r[15] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[14] as u32) ^ (r[15] as u32).rotate_right(14)) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[16] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[16] as u32) ^ (r[13] as u32)) as u64;
                r[14] = ((r[15] as u32) ^ (r[14] as u32)) as u64;
                r[16] = ((r[14] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(468u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[16] as u32))) as u64;
                r[16] = ((r[15] as u32).rotate_right(24)) as u64;
                r[17] = ((r[13] as u32).rotate_right(19)) as u64;
                r[14] = ((r[16] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[17] as u32))) as u64;
                r[15] = ((r[13] as u32) ^ (r[15] as u32)) as u64;
                r[16] = ((r[15] as u32).rotate_right(4)) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[16] = ((r[13] as u32).rotate_right(15)) as u64;
                r[17] = ((r[14] as u32).rotate_right(22)) as u64;
                r[15] = ((r[17] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[16] as u32))) as u64;
                r[16] = ((r[14] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(464u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[16] = ((r[13] as u32) ^ (r[16] as u32)) as u64;
                r[13] = ((r[16] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(488u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[17] = ((r[15] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[15] as u32))) as u64;
                r[13] = ((r[16] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[15] = ((r[13] as u32).wrapping_add((r[17] as u32))) as u64;
                r[14] = ((r[17] as u32).wrapping_add((r[16] as u32))) as u64;
                carry = (r[10] as u32).overflowing_add(1u32).1;
                r[10] = ((r[10] as u32).wrapping_add(1u32)) as u64;
                zero = (r[10] as u32) == 0;
                block = if !carry { 0x102f38ad0 } else { 0x102f38b70 };
                continue;
            }
            0x102f38b70 => {
                r[8] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[15] as u32) ^ (r[14] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f38b7c => {
                r[9] = ((r[2] as u32) & 255u32) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[9] = ((r[9] as u32).wrapping_add(480u32)) as u64;
                r[9] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[1] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[3] as u32).rotate_right(19)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[2] as u32))) as u64;
                r[11] = ((r[4] as u32).rotate_right(30)) as u64;
                r[12] = ((r[9] as u32).rotate_right(12)) as u64;
                r[11] = ((r[3] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[4] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(18)) as u64;
                r[14] = ((r[12] as u32).rotate_right(19)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(12)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(15)) as u64;
                r[13] = ((r[13] as u32).wrapping_sub(3386u32)) as u64;
                r[14] = (22298u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[14] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = (38523u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (40975u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = (28627u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (30778u32 << 16)) as u64;
                r[14] = ((r[10] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(324u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[12] = ((r[9] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = (1476u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (36744u32 << 16)) as u64;
                r[10] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(473u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32).rotate_right(20)) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = (22230u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (50547u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(470u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(415u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[9] as u32).rotate_right(9)) as u64;
                r[14] = (4294944908u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294937370u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[14] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[11] = (13953u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (63766u32 << 16)) as u64;
                r[11] = ((r[10] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[12] as u32).rotate_right(31)) as u64;
                r[10] = ((r[13] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(8)) as u64;
                r[14] = ((r[9] as u32).rotate_right(1)) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                block = if ((r[9] as u32) & (1 << 14)) == 0 {
                    0x102f38d14
                } else {
                    0x102f38cc8
                };
                continue;
            }
            0x102f38cc8 => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[10] as u32).rotate_right(29)) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[11] as u32).rotate_right(13)) as u64;
                r[10] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = (43142u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (27032u32 << 16)) as u64;
                r[10] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[13] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(177u32)) as u64;
                r[11] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[13] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                block = 0x102f38d14;
            }
            0x102f38d14 => {
                r[13] = (41141u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (55279u32 << 16)) as u64;
                r[13] = ((r[11] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(223u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(22)) as u64;
                r[14] = (4294957598u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[9] as u32).wrapping_sub(2146u32)) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (43807u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (25454u32 << 16)) as u64;
                r[12] = ((r[9] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(323u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(22)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(268u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[12] = ((r[9] as u32).rotate_right(12)) as u64;
                r[13] = (21780u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294942225u32) as u64;
                r[13] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = (56565u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (59551u32 << 16)) as u64;
                r[8] = ((r[10] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[9] as u32).rotate_right(23)) as u64;
                block = 0x102f40500;
                continue;
            }
            0x102f38de0 => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[3] as u32) ^ (r[1] as u32)) as u64;
                r[10] = ((r[9] as u32).rotate_right(18)) as u64;
                r[11] = ((r[8] as u32) ^ (r[3] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                zero = ((r[2] as u32) & 2147483648u32) == 0;
                r[9] = (if zero { (r[1] as u32) } else { (r[9] as u32) }) as u64;
                r[15] = (if zero { (r[3] as u32) } else { (r[11] as u32) }) as u64;
                r[3] = (if zero { (r[4] as u32) } else { (r[8] as u32) }) as u64;
                r[8] = (((r[9] as u32) >> 12) & 7u32) as u64;
                r[10] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[11] = (10066u32) as u64;
                r[12] = (30131u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (14736u32 << 16)) as u64;
                r[13] = (58620u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (10505u32 << 16)) as u64;
                r[14] = (4294961392u32) as u64;
                r[16] = (30195u32) as u64;
                r[17] = (4294938917u32) as u64;
                r[0] = (4294950368u32) as u64;
                r[1] = (61490u32) as u64;
                r[1] = (((r[1] as u32) & 65535u32) | (33950u32 << 16)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                block = 0x102f38e40;
            }
            0x102f38e40 => {
                r[3] = ((r[3] as u32) ^ (r[9] as u32)) as u64;
                r[2] = ((r[2] as u32).wrapping_add((r[15] as u32))) as u64;
                r[4] = ((r[3] as u32).wrapping_sub(1510u32)) as u64;
                r[5] = ((r[2] as u32).wrapping_add((r[11] as u32))) as u64;
                r[4] = ((r[5] as u32) ^ (r[4] as u32)) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[4] as u32))) as u64;
                r[2] = ((r[2] as u32).wrapping_add((r[3] as u32))) as u64;
                r[3] = ((r[15] as u32).wrapping_add((r[3] as u32))) as u64;
                r[4] = ((r[3] as u32).wrapping_neg()) as u64;
                r[15] = ((r[2] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[12] as u32))) as u64;
                r[2] = ((r[2] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[3] = ((r[2] as u32) & 255u32) as u64;
                r[3] = ((r[3] as u32).wrapping_add(167u32)) as u64;
                r[3] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[3] as u32) as u64) as usize]) as u64;
                r[4] = ((r[15] as u32) ^ (r[4] as u32)) as u64;
                r[15] = ((r[15] as u32) ^ (r[3] as u32)) as u64;
                r[3] = ((r[4] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[2] = ((r[3] as u32) ^ (r[2] as u32)) as u64;
                r[3] = ((r[4] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[4] = ((r[2] as u32) & 255u32) as u64;
                r[4] = ((r[4] as u32).wrapping_add(371u32)) as u64;
                r[4] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[4] as u32) as u64) as usize]) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[4] as u32))) as u64;
                r[4] = ((r[3] as u32).rotate_right(13)) as u64;
                r[4] = ((r[4] as u32).wrapping_add((r[14] as u32))) as u64;
                r[5] = ((r[15] as u32).wrapping_add((r[16] as u32))) as u64;
                r[2] = ((r[5] as u32) ^ (r[2] as u32)) as u64;
                r[2] = ((r[2] as u32) ^ (r[4] as u32)) as u64;
                r[4] = ((r[15] as u32).rotate_right(14)) as u64;
                r[3] = ((r[3] as u32).wrapping_sub((r[4] as u32))) as u64;
                r[4] = ((r[2] as u32).rotate_right(25)) as u64;
                r[5] = ((r[3] as u32).rotate_right(14)) as u64;
                r[15] = ((r[5] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[4] as u32))) as u64;
                r[4] = ((r[2] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[2] = ((r[3] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[3] = ((r[4] as u32).rotate_right(28)) as u64;
                r[3] = ((r[3] as u32).wrapping_add((r[17] as u32))) as u64;
                r[5] = ((r[2] as u32).wrapping_add((r[0] as u32))) as u64;
                r[3] = ((r[5] as u32) ^ (r[3] as u32)) as u64;
                r[15] = ((r[3] as u32).wrapping_add((r[15] as u32))) as u64;
                r[3] = ((r[2] as u32).wrapping_add((r[1] as u32))) as u64;
                r[3] = ((r[3] as u32) ^ (r[4] as u32)) as u64;
                carry = (r[10] as u32) >= 1u32;
                r[10] = ((r[10] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[10] as u32) == 0;
                block = if !zero { 0x102f38e40 } else { 0x102f38ef8 };
                continue;
            }
            0x102f38ef8 => {
                block = if ((r[2] as u32) & (1 << 2)) == 0 {
                    0x102f38f44
                } else {
                    0x102f38efc
                };
                continue;
            }
            0x102f38efc => {
                r[10] = ((r[3] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[15] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(482u32)) as u64;
                r[11] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[15] as u32))) as u64;
                r[12] = (53705u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (38254u32 << 16)) as u64;
                r[10] = ((r[9] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[12] = (52223u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (30274u32 << 16)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[15] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = (62211u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (3427u32 << 16)) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[3] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                block = 0x102f38f44;
            }
            0x102f38f44 => {
                r[10] = ((r[9] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[11] = ((r[15] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(12)) as u64;
                r[12] = ((r[3] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(4)) as u64;
                r[14] = ((r[10] as u32).rotate_right(8)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(453u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[14] = ((r[9] as u32).rotate_right(25)) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(18u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[12] = (13915u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (55021u32 << 16)) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[10] as u32).rotate_right(14)) as u64;
                r[13] = (4294953359u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[8] as u32).wrapping_add(3041u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                block = 0x102f3a9b4;
                continue;
            }
            0x102f38fec => {
                r[9] = ((r[1] as u32) ^ (r[2] as u32).rotate_right(3)) as u64;
                r[8] = ((r[2] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[10] = ((r[8] as u32).wrapping_sub((r[4] as u32))) as u64;
                r[11] = ((r[3] as u32) ^ (r[4] as u32).rotate_right(5)) as u64;
                r[8] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[8] as u32).wrapping_add(39u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32) ^ (r[4] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(8)) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(48u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[10] as u32) ^ (r[11] as u32).rotate_right(29)) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32).rotate_right(15)) as u64;
                r[10] = (11302u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (5565u32 << 16)) as u64;
                r[14] = ((r[13] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(410u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[12] = ((r[9] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[14] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                block = if ((r[9] as u32) & (1 << 10)) == 0 {
                    0x102f39134
                } else {
                    0x102f39070
                };
                continue;
            }
            0x102f39070 => {
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(213u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[13] = (58118u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (62972u32 << 16)) as u64;
                r[12] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32).rotate_right(24)) as u64;
                r[13] = (60884u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (62710u32 << 16)) as u64;
                r[13] = ((r[11] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(9)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(4)) as u64;
                r[14] = (9925u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294937783u32) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32).rotate_right(16)) as u64;
                r[14] = ((r[13] as u32).rotate_right(25)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[13] as u32).rotate_right(24)) as u64;
                r[14] = (28120u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294963010u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[14] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = (34984u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (3169u32 << 16)) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                block = 0x102f39134;
            }
            0x102f39134 => {
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = (774u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (30867u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[15] = (62097u32) as u64;
                r[15] = (((r[15] as u32) & 65535u32) | (64493u32 << 16)) as u64;
                r[12] = ((r[9] as u32)
                    .wrapping_mul((r[15] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[13] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(268u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[14] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(486u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(404u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[11] as u32).rotate_right(17)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(20)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[12] as u32).rotate_right(6)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(12)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                block = if ((r[8] as u32) & (1 << 13)) == 0 {
                    0x102f3c220
                } else {
                    0x102f391bc
                };
                continue;
            }
            0x102f391bc => {
                r[11] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(9)) as u64;
                r[13] = (4294942826u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32).wrapping_add(3015u32)) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[10] as u32).rotate_right(12)) as u64;
                r[13] = (4294949801u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (10771u32) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[9] as u32).rotate_right(3)) as u64;
                r[12] = ((r[11] as u32).rotate_right(26)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[9] as u32).rotate_right(19)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(22)) as u64;
                r[13] = ((r[11] as u32).rotate_right(4)) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(6)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                block = 0x102f3c220;
                continue;
            }
            0x102f3925c => {
                r[8] = (((r[2] as u32) >> 11) & 7u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[10] = (28536u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (62666u32 << 16)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                block = 0x102f39274;
            }
            0x102f39274 => {
                r[11] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[12] = ((r[1] as u32).wrapping_add((r[3] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[3] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[14] = ((r[11] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(255u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[14] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[14] as u32) ^ (r[12] as u32)) as u64;
                r[14] = ((r[11] as u32).rotate_right(14)) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[1] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(5)) as u64;
                r[3] = ((r[13] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[4] = ((r[1] as u32) ^ (r[11] as u32)) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f39274 } else { 0x102f392d4 };
                continue;
            }
            0x102f392d4 => {
                r[11] = ((r[1] as u32).wrapping_add((r[2] as u32))) as u64;
                r[9] = ((r[1] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[10] = ((r[11] as u32).rotate_right(28)) as u64;
                r[12] = ((r[3] as u32).wrapping_sub((r[4] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[4] as u32))) as u64;
                r[10] = ((r[9] as u32) >> 31) as u64;
                r[10] = ((r[10] as u32).wrapping_add(1u32)) as u64;
                r[14] = (55911u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (7601u32 << 16)) as u64;
                r[15] = (3696u32) as u64;
                r[15] = (((r[15] as u32) & 65535u32) | (56220u32 << 16)) as u64;
                block = 0x102f39300;
            }
            0x102f39300 => {
                r[13] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32)
                    .wrapping_mul((r[14] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[11] as u32).rotate_right(15)) as u64;
                r[16] = ((r[12] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(496u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32) ^ (r[16] as u32)) as u64;
                r[16] = ((r[13] as u32).wrapping_mul((r[15] as u32))) as u64;
                r[12] = ((r[16] as u32) ^ (r[12] as u32)) as u64;
                r[16] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[16] as u32) ^ (r[13] as u32)) as u64;
                carry = (r[10] as u32) >= 1u32;
                r[10] = ((r[10] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[10] as u32) == 0;
                block = if !zero { 0x102f39300 } else { 0x102f3933c };
                continue;
            }
            0x102f3933c => {
                r[10] = ((r[11] as u32).rotate_right(29)) as u64;
                r[14] = ((r[12] as u32).rotate_right(20)) as u64;
                r[10] = ((r[14] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[13] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(504u32)) as u64;
                r[11] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                block = if ((r[9] as u32) & (1 << 24)) == 0 {
                    0x102f3939c
                } else {
                    0x102f39368
                };
                continue;
            }
            0x102f39368 => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(47u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = (36091u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (60387u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                block = 0x102f3939c;
            }
            0x102f3939c => {
                r[13] = ((r[10] as u32) & 7u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(1u32)) as u64;
                r[14] = (58062u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (23474u32 << 16)) as u64;
                block = 0x102f393ac;
            }
            0x102f393ac => {
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32).rotate_right(20)) as u64;
                r[15] = ((r[12] as u32) & 255u32) as u64;
                r[15] = ((r[15] as u32).wrapping_add(472u32)) as u64;
                r[15] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[15] as u32) as u64) as usize]) as u64;
                r[11] = ((r[15] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[15] = ((r[9] as u32) & 255u32) as u64;
                r[15] = ((r[15] as u32).wrapping_add(51u32)) as u64;
                r[15] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[15] as u32) as u64) as usize]) as u64;
                r[12] = ((r[15] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[15] = ((r[12] as u32).rotate_right(12)) as u64;
                r[16] = ((r[9] as u32).rotate_right(12)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[15] = ((r[11] as u32).rotate_right(8)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[15] as u32))) as u64;
                carry = (r[13] as u32) >= 1u32;
                r[13] = ((r[13] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[13] as u32) == 0;
                block = if !zero { 0x102f393ac } else { 0x102f39414 };
                continue;
            }
            0x102f39414 => {
                block = if ((r[9] as u32) & (1 << 26)) == 0 {
                    0x102f40c00
                } else {
                    0x102f39418
                };
                continue;
            }
            0x102f39418 => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(5)) as u64;
                r[14] = (4294958082u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (6526u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[14] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(26)) as u64;
                r[14] = ((r[11] as u32).rotate_right(19)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(5)) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[14] = (31710u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[10] as u32).wrapping_sub(473u32)) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[14] as u32)) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[11] = (21380u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (18189u32 << 16)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[12] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(430u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                block = 0x102f40c00;
                continue;
            }
            0x102f394a0 => {
                block = if ((r[2] as u32) & (1 << 9)) == 0 {
                    0x102f39530
                } else {
                    0x102f394a4
                };
                continue;
            }
            0x102f394a4 => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[3] as u32).wrapping_add((r[1] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[3] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[3] as u32))) as u64;
                r[8] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[8] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(40u32)) as u64;
                r[12] = (4360458240u64) as u64;
                r[12] = ((r[12]).wrapping_add(1256u64)) as u64;
                r[11] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(24)) as u64;
                r[12] = (4294956403u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (30783u32) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[9] as u32).rotate_right(13)) as u64;
                r[8] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[8] as u32).rotate_right(2)) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[8] as u32).rotate_right(4)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(11)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[1] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[3] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[1] as u32).rotate_right(1)) as u64;
                r[9] = ((r[3] as u32).rotate_right(15)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[4] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                block = 0x102f39530;
            }
            0x102f39530 => {
                block = if ((r[1] as u32) & (1 << 9)) == 0 {
                    0x102f39558
                } else {
                    0x102f39534
                };
                continue;
            }
            0x102f39534 => {
                r[8] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[9] = ((r[3] as u32) & 255u32) as u64;
                r[10] = (4360458240u64) as u64;
                r[10] = ((r[10]).wrapping_add(1256u64)) as u64;
                r[9] = ((r[9] as u32).wrapping_add(355u32)) as u64;
                r[9] =
                    (TABLE[((r[10] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[2] = ((r[9] as u32).wrapping_add((r[2] as u32))) as u64;
                r[4] = ((r[2] as u32).wrapping_add((r[8] as u32))) as u64;
                r[3] = ((r[4] as u32) ^ (r[3] as u32)) as u64;
                block = 0x102f39558;
            }
            0x102f39558 => {
                r[8] = ((r[2] as u32) >> 31) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[10] = (46013u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (63845u32 << 16)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[11] = (23239u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (10773u32 << 16)) as u64;
                r[12] = (11802u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (61966u32 << 16)) as u64;
                block = 0x102f39580;
            }
            0x102f39580 => {
                r[13] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[14] = ((r[1] as u32).wrapping_add((r[3] as u32))) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[15] = ((r[13] as u32) ^ (r[3] as u32)) as u64;
                r[14] = ((r[15] as u32) ^ (r[14] as u32)) as u64;
                r[16] = ((r[14] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(214u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[15] = ((r[13] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[15] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[16] as u32))) as u64;
                r[16] = ((r[15] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(199u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[14] = ((r[14] as u32) ^ (r[16] as u32)) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32).rotate_right(13)) as u64;
                r[14] = ((r[14] as u32) ^ (r[15] as u32).rotate_right(27)) as u64;
                r[16] = ((r[13] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(16u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[15] = ((r[15] as u32) ^ (r[16] as u32)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[15] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[14] as u32))) as u64;
                r[15] = ((r[13] as u32) ^ (r[15] as u32)) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32).rotate_right(23)) as u64;
                r[14] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[1] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[3] = ((r[13] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[15] as u32))) as u64;
                r[4] = ((r[14] as u32).wrapping_neg()) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f39580 } else { 0x102f395fc };
                continue;
            }
            0x102f395fc => {
                r[9] = (4294967288u32) as u64;
                r[9] = ((r[9] as u32) | !((r[1] as u32) >> 10)) as u64;
                r[10] = (6945u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (20345u32 << 16)) as u64;
                block = 0x102f3960c;
            }
            0x102f3960c => {
                r[11] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[12] = ((r[3] as u32).rotate_right(16)) as u64;
                r[12] = ((r[2] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[14] = ((r[12] as u32).rotate_right(18)) as u64;
                r[13] = ((r[13] as u32) ^ (r[3] as u32)) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[14] = ((r[11] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(290u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[14] as u32) ^ (r[11] as u32)) as u64;
                r[14] = ((r[13] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(205u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32) ^ (r[14] as u32)) as u64;
                r[13] = ((r[11] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[14] = ((r[11] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(295u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[14] = ((r[12] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(213u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[13] as u32).rotate_right(20)) as u64;
                r[15] = ((r[11] as u32).rotate_right(21)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[15] as u32))) as u64;
                r[2] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[3] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[2] as u32).rotate_right(18)) as u64;
                r[4] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                carry = (r[9] as u32).overflowing_add(1u32).1;
                r[9] = ((r[9] as u32).wrapping_add(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !carry { 0x102f3960c } else { 0x102f396b0 };
                continue;
            }
            0x102f396b0 => {
                r[8] = ((r[2] as u32) ^ (r[1] as u32)) as u64;
                block = 0x102f4097c;
                continue;
            }
            0x102f396b8 => {
                block = if ((r[2] as u32) & (1 << 27)) == 0 {
                    0x102f39730
                } else {
                    0x102f396bc
                };
                continue;
            }
            0x102f396bc => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[3] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[1] as u32)) as u64;
                r[10] = (49993u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (16810u32 << 16)) as u64;
                r[10] = ((r[8] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[3] as u32))) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(64u32)) as u64;
                r[12] = (4360458240u64) as u64;
                r[12] = ((r[12]).wrapping_add(1256u64)) as u64;
                r[11] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = (28865u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (31808u32 << 16)) as u64;
                r[11] = ((r[8] as u32).wrapping_mul((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[9] as u32).rotate_right(31)) as u64;
                r[10] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[12] = ((r[10] as u32).rotate_right(13)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(24)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[1] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[3] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[1] as u32).rotate_right(30)) as u64;
                r[4] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                block = 0x102f39730;
            }
            0x102f39730 => {
                r[8] = (((r[1] as u32) >> 8) & 7u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[10] = (4294960040u32) as u64;
                r[11] = (21819u32) as u64;
                r[12] = (4294939062u32) as u64;
                r[13] = (10203u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (11691u32 << 16)) as u64;
                block = 0x102f39754;
            }
            0x102f39754 => {
                r[14] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[15] = ((r[2] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[16] = ((r[14] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(155u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[17] = ((r[16] as u32).wrapping_add((r[3] as u32))) as u64;
                r[14] = ((r[2] as u32).wrapping_add((r[14] as u32))) as u64;
                r[0] = ((r[17] as u32).rotate_right(6)) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[16] as u32))) as u64;
                r[16] = ((r[0] as u32).wrapping_add((r[10] as u32))) as u64;
                r[0] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[15] = ((r[0] as u32) ^ (r[15] as u32)) as u64;
                r[0] = ((r[14] as u32).rotate_right(17)) as u64;
                r[15] = ((r[15] as u32) ^ (r[16] as u32)) as u64;
                r[16] = ((r[15] as u32).rotate_right(9)) as u64;
                r[17] = ((r[0] as u32).wrapping_add((r[17] as u32))) as u64;
                r[16] = ((r[17] as u32).wrapping_add((r[16] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[15] = ((r[15] as u32) ^ (r[16] as u32).rotate_right(26)) as u64;
                r[17] = ((r[14] as u32).rotate_right(15)) as u64;
                r[17] = ((r[17] as u32).wrapping_add(2979u32)) as u64;
                r[0] = ((r[15] as u32).wrapping_add((r[12] as u32))) as u64;
                r[16] = ((r[17] as u32) ^ (r[16] as u32)) as u64;
                r[16] = ((r[16] as u32) ^ (r[0] as u32)) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[16] as u32))) as u64;
                r[2] = ((r[14] as u32).wrapping_neg()) as u64;
                r[14] = ((r[16] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[3] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = ((r[2] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(78u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[4] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f39754 } else { 0x102f397e0 };
                continue;
            }
            0x102f397e0 => {
                block = if ((r[2] as u32) & (1 << 29)) == 0 {
                    0x102f39878
                } else {
                    0x102f397e4
                };
                continue;
            }
            0x102f397e4 => {
                r[9] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[10] = ((r[3] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[3] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[1] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(22)) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[10] as u32).rotate_right(3)) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = (26497u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (2119u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(246u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = (23883u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (39562u32 << 16)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(426u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(22)) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[1] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[11] as u32).rotate_right(14)) as u64;
                r[3] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[4] = ((r[1] as u32) ^ (r[11] as u32)) as u64;
                block = 0x102f39878;
            }
            0x102f39878 => {
                r[9] = ((r[3] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(40u32)) as u64;
                r[9] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[10] = ((r[2] as u32) ^ (r[1] as u32).rotate_right(3)) as u64;
                r[9] = ((r[9] as u32) ^ (r[1] as u32)) as u64;
                r[11] = (57787u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (14656u32 << 16)) as u64;
                r[11] = ((r[4] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[3] as u32)) as u64;
                r[12] = ((r[4] as u32).wrapping_sub((r[10] as u32))) as u64;
                block = if ((r[9] as u32) & (1 << 22)) == 0 {
                    0x102f40c00
                } else {
                    0x102f398a4
                };
                continue;
            }
            0x102f398a4 => {
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(391u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(23)) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(9)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(320u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32).rotate_right(24)) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[13] as u32).wrapping_neg()) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(406u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[15] = ((r[11] as u32) ^ (r[10] as u32).rotate_right(13)) as u64;
                r[10] = ((r[15] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(167u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[11] = ((r[14] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = ((r[15] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[15] as u32)) as u64;
                block = 0x102f40c00;
                continue;
            }
            0x102f39940 => {
                block = if ((r[2] as u32) & (1 << 7)) == 0 {
                    0x102f39978
                } else {
                    0x102f39944
                };
                continue;
            }
            0x102f39944 => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[1] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[10] = ((r[9] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(453u32)) as u64;
                r[11] = (4360458240u64) as u64;
                r[11] = ((r[11]).wrapping_add(1256u64)) as u64;
                r[10] =
                    (TABLE[((r[11] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[1] as u32))) as u64;
                r[8] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[1] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[11] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[3] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[4] = ((r[8] as u32) ^ (r[1] as u32)) as u64;
                block = 0x102f39978;
            }
            0x102f39978 => {
                block = if ((r[1] as u32) & (1 << 6)) == 0 {
                    0x102f39a08
                } else {
                    0x102f3997c
                };
                continue;
            }
            0x102f3997c => {
                r[8] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[9] = (14076u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (25338u32 << 16)) as u64;
                r[9] = ((r[3] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[2] as u32)) as u64;
                r[10] = ((r[8] as u32) ^ (r[3] as u32)) as u64;
                r[11] = ((r[9] as u32).rotate_right(1)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[8] as u32).rotate_right(14)) as u64;
                r[12] = (4294960933u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (10145u32) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[8] as u32).rotate_right(25)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[9] as u32).rotate_right(4)) as u64;
                r[12] = ((r[10] as u32).rotate_right(25)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[10] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(285u32)) as u64;
                r[13] = (4360458240u64) as u64;
                r[13] = ((r[13]).wrapping_add(1256u64)) as u64;
                r[12] =
                    (TABLE[((r[13] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[2] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = (32114u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (61469u32 << 16)) as u64;
                r[3] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[4] = ((r[2] as u32).wrapping_add((r[8] as u32))) as u64;
                block = 0x102f39a08;
            }
            0x102f39a08 => {
                r[8] = (((r[2] as u32) >> 19) & 7u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[10] = (11333u32) as u64;
                r[11] = (4294952226u32) as u64;
                r[12] = (26269u32) as u64;
                r[13] = (14675u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (52826u32 << 16)) as u64;
                r[14] = (42155u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (39042u32 << 16)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                block = 0x102f39a34;
            }
            0x102f39a34 => {
                r[15] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[16] = ((r[3] as u32).rotate_right(31)) as u64;
                r[17] = ((r[15] as u32).rotate_right(20)) as u64;
                r[16] = ((r[17] as u32).wrapping_add((r[16] as u32))) as u64;
                r[16] = ((r[16] as u32) ^ (r[1] as u32)) as u64;
                r[17] = ((r[16] as u32).rotate_right(28)) as u64;
                r[0] = ((r[15] as u32) ^ (r[3] as u32)) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[10] as u32))) as u64;
                r[1] = ((r[0] as u32).wrapping_add((r[11] as u32))) as u64;
                r[17] = ((r[17] as u32) ^ (r[1] as u32)) as u64;
                r[1] = ((r[0] as u32).rotate_right(10)) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[17] = ((r[1] as u32).wrapping_add((r[12] as u32))) as u64;
                r[1] = ((r[15] as u32).wrapping_add(2431u32)) as u64;
                r[17] = ((r[1] as u32) ^ (r[17] as u32)) as u64;
                r[16] = ((r[17] as u32).wrapping_add((r[16] as u32))) as u64;
                r[17] = ((r[0] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[13] as u32))) as u64;
                r[15] = ((r[16] as u32).wrapping_add((r[15] as u32))) as u64;
                r[0] = ((r[15] as u32) & 255u32) as u64;
                r[0] = ((r[0] as u32).wrapping_add(374u32)) as u64;
                r[0] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[0] as u32) as u64) as usize]) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[17] as u32))) as u64;
                r[17] = ((r[17] as u32) ^ (r[0] as u32)) as u64;
                r[0] = ((r[16] as u32).wrapping_add((r[17] as u32))) as u64;
                r[15] = ((r[0] as u32).wrapping_add((r[15] as u32))) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[14] as u32))) as u64;
                r[0] = ((r[16] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[17] = ((r[15] as u32).wrapping_add((r[17] as u32))) as u64;
                r[16] = ((r[15] as u32).wrapping_add((r[16] as u32))) as u64;
                r[15] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                r[16] = ((r[17] as u32) ^ (r[0] as u32)) as u64;
                r[0] = ((r[15] as u32).rotate_right(9)) as u64;
                r[1] = ((r[16] as u32).rotate_right(11)) as u64;
                r[17] = ((r[17] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[17] = ((r[17] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[0] = ((r[16] as u32).rotate_right(21)) as u64;
                r[1] = ((r[17] as u32).rotate_right(2)) as u64;
                r[15] = ((r[0] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[1] as u32))) as u64;
                r[0] = ((r[17] as u32).rotate_right(13)) as u64;
                r[1] = ((r[15] as u32).rotate_right(11)) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[1] = ((r[16] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[16] = ((r[1] as u32).rotate_right(9)) as u64;
                r[3] = ((r[15] as u32) ^ (r[17] as u32)) as u64;
                r[17] = ((r[3] as u32).rotate_right(15)) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[17] as u32))) as u64;
                r[4] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f39a34 } else { 0x102f39b00 };
                continue;
            }
            0x102f39b00 => {
                r[9] = ((r[2] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[10] = (18807u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (47293u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[1] as u32).wrapping_add((r[3] as u32))) as u64;
                r[11] = (30968u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (43254u32 << 16)) as u64;
                r[11] = ((r[3] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[11] as u32).wrapping_sub((r[4] as u32))) as u64;
                r[13] = ((r[4] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[14] = ((r[10] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(143u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[14] = (22244u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (59919u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[8] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[11] = (31298u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (35436u32 << 16)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[8] as u32).rotate_right(3)) as u64;
                r[14] = (4294941947u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (7307u32) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[14] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[13] as u32).rotate_right(17)) as u64;
                r[12] = ((r[8] as u32).rotate_right(6)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[13] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(17)) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[9] as u32).rotate_right(26)) as u64;
                r[13] = ((r[11] as u32).rotate_right(1)) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                block = 0x102f3a028;
                continue;
            }
            0x102f39bb8 => {
                r[8] = ((r[1] as u32).wrapping_sub((r[2] as u32))) as u64;
                r[9] = (32294u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (20398u32 << 16)) as u64;
                r[9] = ((r[3] as u32).wrapping_mul((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[2] as u32)) as u64;
                r[10] = ((r[4] as u32) ^ (r[3] as u32)) as u64;
                r[11] = ((r[8] as u32).rotate_right(23)) as u64;
                r[11] = ((r[4] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[11] as u32).rotate_right(8)) as u64;
                r[14] = (4294962387u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294951881u32) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[14] as u32) ^ (r[10] as u32)) as u64;
                r[14] = ((r[14] as u32) ^ (r[9] as u32)) as u64;
                r[8] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[13] as u32).rotate_right(18)) as u64;
                r[15] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[14] as u32) & 255u32) as u64;
                r[10] = ((r[8] as u32).wrapping_add(121u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[14] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[15] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                block = if ((r[10] as u32) & (1 << 19)) == 0 {
                    0x102f39cc4
                } else {
                    0x102f39c34
                };
                continue;
            }
            0x102f39c34 => {
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(21)) as u64;
                r[14] = (30918u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[9] as u32).wrapping_sub(2440u32)) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = (17419u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (55780u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(2)) as u64;
                r[14] = ((r[12] as u32).rotate_right(25)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = (2263u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (31926u32 << 16)) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = (55475u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (4028u32 << 16)) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(126u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = (43821u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (27332u32 << 16)) as u64;
                r[12] = ((r[9] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                block = 0x102f39cc4;
            }
            0x102f39cc4 => {
                block = if ((r[9] as u32) & (1 << 18)) == 0 {
                    0x102f39d84
                } else {
                    0x102f39cc8
                };
                continue;
            }
            0x102f39cc8 => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(27)) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(24)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[14] = ((r[13] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(400u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[10] = ((r[14] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = ((r[10] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(217u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(56u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(29)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(8)) as u64;
                r[14] = ((r[11] as u32).rotate_right(13)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(23)) as u64;
                r[14] = (8040u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294952629u32) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[14] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(19)) as u64;
                r[14] = (4294942724u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294937873u32) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                block = 0x102f39d84;
            }
            0x102f39d84 => {
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(20u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[15] = (24169u32) as u64;
                r[15] = (((r[15] as u32) & 65535u32) | (64551u32 << 16)) as u64;
                r[14] = ((r[14] as u32).wrapping_mul((r[15] as u32))) as u64;
                r[12] = ((r[14] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = (44362u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (28877u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[13] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(203u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[14] = ((r[12] as u32).rotate_right(13)) as u64;
                r[15] = ((r[9] as u32).rotate_right(8)) as u64;
                r[14] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[13] as u32).rotate_right(14)) as u64;
                r[15] = (4294963144u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = (4294937837u32) as u64;
                r[15] = ((r[11] as u32).wrapping_add((r[15] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[15] as u32)) as u64;
                r[10] = ((r[14] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(156u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                block = 0x102f3cc10;
                continue;
            }
            0x102f39e30 => {
                r[8] = (34057u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (58629u32 << 16)) as u64;
                r[8] = ((r[2] as u32)
                    .wrapping_mul((r[8] as u32))
                    .wrapping_add((r[1] as u32))) as u64;
                r[9] = ((r[4] as u32).rotate_right(25)) as u64;
                r[10] = ((r[8] as u32).rotate_right(10)) as u64;
                r[11] = ((r[2] as u32) ^ (r[3] as u32).rotate_right(13)) as u64;
                r[10] = ((r[3] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[8] as u32) ^ (r[4] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(26)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub(3034u32)) as u64;
                r[13] = (4294939649u32) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(5)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = (13145u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (10071u32 << 16)) as u64;
                r[10] = ((r[8] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[12] = (63706u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (25935u32 << 16)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[9] as u32).rotate_right(17)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = (10164u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (61651u32 << 16)) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(18)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = (58516u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (33021u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = (57400u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (8660u32 << 16)) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[11] as u32).wrapping_add(427u32)) as u64;
                r[11] = (4360458240u64) as u64;
                r[11] = ((r[11]).wrapping_add(1256u64)) as u64;
                r[13] =
                    (TABLE[((r[11] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[13] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = (33280u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (53882u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(11)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[13] = (39135u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (48726u32 << 16)) as u64;
                r[13] = ((r[12] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[14] = ((r[10] as u32).rotate_right(1)) as u64;
                r[15] = ((r[9] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[16] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = (41557u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (40663u32 << 16)) as u64;
                r[8] = ((r[13] as u32)
                    .wrapping_mul((r[9] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[10] = ((r[16] as u32).rotate_right(21)) as u64;
                r[10] = ((r[15] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[8] as u32).rotate_right(8)) as u64;
                r[12] = ((r[16] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = (4294967288u32) as u64;
                r[13] = ((r[13] as u32) | !((r[9] as u32) >> 18)) as u64;
                r[14] = (51003u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (28429u32 << 16)) as u64;
                block = 0x102f39f7c;
            }
            0x102f39f7c => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[15] = ((r[10] as u32).rotate_right(14)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[15] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[15] as u32) ^ (r[10] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[15] = ((r[8] as u32) & 255u32) as u64;
                r[15] = ((r[15] as u32).wrapping_add(241u32)) as u64;
                r[15] =
                    (TABLE[((r[11] - 4360459496u64) / 4 + (r[15] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[15] as u32))) as u64;
                carry = (r[13] as u32).overflowing_add(1u32).1;
                r[13] = ((r[13] as u32).wrapping_add(1u32)) as u64;
                zero = (r[13] as u32) == 0;
                block = if !carry { 0x102f39f7c } else { 0x102f39fb4 };
                continue;
            }
            0x102f39fb4 => {
                r[11] = (4294967288u32) as u64;
                r[11] = ((r[11] as u32) | !((r[8] as u32) >> 27)) as u64;
                r[13] = (4294934889u32) as u64;
                r[14] = (23492u32) as u64;
                block = 0x102f39fc4;
            }
            0x102f39fc4 => {
                r[12] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[15] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add(((r[9] as u32) << 1))) as u64;
                r[9] = ((r[15] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[15] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[15] = ((r[9] as u32).rotate_right(21)) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[13] as u32))) as u64;
                r[16] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[15] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[15] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[10] as u32).rotate_right(9)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[15] as u32).rotate_right(24)) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[12] as u32).rotate_right(3)) as u64;
                r[16] = ((r[9] as u32).rotate_right(20)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[16] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[15] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                carry = (r[11] as u32).overflowing_add(1u32).1;
                r[11] = ((r[11] as u32).wrapping_add(1u32)) as u64;
                zero = (r[11] as u32) == 0;
                block = if !carry { 0x102f39fc4 } else { 0x102f3a024 };
                continue;
            }
            0x102f3a024 => {
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                block = 0x102f3a028;
            }
            0x102f3a028 => {
                r[9] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3a030 => {
                r[8] = (((r[2] as u32) >> 10) & 7u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[9] = (10838u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (718u32 << 16)) as u64;
                r[10] = (28548u32) as u64;
                block = 0x102f3a044;
            }
            0x102f3a044 => {
                r[11] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[12] = ((r[3] as u32).wrapping_mul((r[9] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[1] as u32)) as u64;
                r[13] = ((r[11] as u32) ^ (r[3] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32).rotate_right(21)) as u64;
                r[14] = ((r[13] as u32).rotate_right(4)) as u64;
                r[1] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(25)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[14] = ((r[1] as u32).wrapping_add(3734u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[14] as u32)) as u64;
                r[3] = ((r[13] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[4] = ((r[11] as u32) ^ (r[1] as u32)) as u64;
                carry = (r[8] as u32) >= 1u32;
                r[8] = ((r[8] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[8] as u32) == 0;
                block = if !zero { 0x102f3a044 } else { 0x102f3a080 };
                continue;
            }
            0x102f3a080 => {
                block = if ((r[1] as u32) & (1 << 4)) != 0 {
                    0x102f40730
                } else {
                    0x102f3a084
                };
                continue;
            }
            0x102f3a084 => {
                block = if ((r[2] as u32) & (1 << 16)) != 0 {
                    0x102f40800
                } else {
                    0x102f3a088
                };
                continue;
            }
            0x102f3a088 => {
                block = if ((r[1] as u32) & (1 << 25)) != 0 {
                    0x102f40844
                } else {
                    0x102f3a08c
                };
                continue;
            }
            0x102f3a08c => {
                block = if ((r[2] as u32) & (1 << 18)) != 0 {
                    0x102f408e4
                } else {
                    0x102f3a090
                };
                continue;
            }
            0x102f3a090 => {
                block = 0x102f40978;
                continue;
            }
            0x102f3a094 => {
                r[8] = ((r[1] as u32) ^ (r[2] as u32).rotate_right(30)) as u64;
                r[9] = ((r[4] as u32).rotate_right(31)) as u64;
                r[10] = ((r[3] as u32).wrapping_add((r[2] as u32))) as u64;
                r[9] = ((r[3] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[8] as u32).rotate_right(29)) as u64;
                r[12] = (23489u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (4294951600u32) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[4] as u32))) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[9] as u32).rotate_right(3)) as u64;
                r[8] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[8] as u32).wrapping_add(322u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(14u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (57998u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (7039u32 << 16)) as u64;
                r[13] = ((r[12] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(511u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(490u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(13)) as u64;
                r[14] = ((r[9] as u32).rotate_right(12)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(11)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[13] = (60830u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (62786u32 << 16)) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = (29547u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (8749u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(384u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(9)) as u64;
                r[14] = ((r[10] as u32).rotate_right(29)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(10)) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[14] = (4294943219u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (19164u32) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(1)) as u64;
                r[10] = ((r[10] as u32) ^ (r[9] as u32).rotate_right(22)) as u64;
                r[14] = ((r[12] as u32).rotate_right(11)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[14] = ((r[9] as u32).rotate_right(27)) as u64;
                r[15] = ((r[13] as u32).rotate_right(6)) as u64;
                r[15] = ((r[12] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[14] = ((r[15] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[15] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[16] = ((r[15] as u32).rotate_right(7)) as u64;
                r[17] = (8555u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[17] as u32))) as u64;
                r[17] = (11450u32) as u64;
                r[17] = ((r[13] as u32).wrapping_add((r[17] as u32))) as u64;
                r[14] = ((r[14] as u32) ^ (r[16] as u32)) as u64;
                r[14] = ((r[14] as u32) ^ (r[17] as u32)) as u64;
                r[15] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32).rotate_right(27)) as u64;
                zero = ((r[10] as u32) & 33554432u32) == 0;
                r[9] = (if zero { (r[9] as u32) } else { (r[15] as u32) }) as u64;
                r[11] = (if zero { (r[11] as u32) } else { (r[13] as u32) }) as u64;
                r[12] = (if zero { (r[12] as u32) } else { (r[14] as u32) }) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32).rotate_right(31)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(213u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32).rotate_right(4)) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = (14658u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (17474u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(222u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (53043u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (23440u32 << 16)) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(10)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (34092u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (11959u32 << 16)) as u64;
                r[10] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(254u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(22)) as u64;
                r[14] = (15750u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294962052u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(219u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (6959u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (29717u32 << 16)) as u64;
                r[13] = ((r[9] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[14] = ((r[11] as u32).rotate_right(2)) as u64;
                r[14] = ((r[9] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[9] = ((r[10] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(355u32)) as u64;
                r[8] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[8] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[8] = ((r[14] as u32) ^ (r[8] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3a328 => {
                r[8] = (((r[2] as u32) >> 8) & 7u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[10] = (65299u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (19248u32 << 16)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[11] = (57496u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (59506u32 << 16)) as u64;
                block = 0x102f3a348;
            }
            0x102f3a348 => {
                r[12] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[13] = ((r[1] as u32).wrapping_add((r[3] as u32))) as u64;
                r[14] = ((r[12] as u32).rotate_right(30)) as u64;
                r[15] = ((r[13] as u32).rotate_right(7)) as u64;
                r[14] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[14] as u32) ^ (r[3] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[14] = ((r[14] as u32) ^ (r[12] as u32)) as u64;
                r[15] = ((r[14] as u32) & 255u32) as u64;
                r[15] = ((r[15] as u32).wrapping_add(23u32)) as u64;
                r[15] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[15] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[14] = ((r[12] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[1] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(352u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[3] = ((r[14] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[4] = ((r[12] as u32) ^ (r[1] as u32).rotate_right(19)) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f3a348 } else { 0x102f3a3ac };
                continue;
            }
            0x102f3a3ac => {
                r[9] = (((r[1] as u32) >> 2) & 7u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(1u32)) as u64;
                r[10] = (52822u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (57762u32 << 16)) as u64;
                r[11] = (4294955363u32) as u64;
                r[12] = (4294951782u32) as u64;
                block = 0x102f3a3c4;
            }
            0x102f3a3c4 => {
                r[13] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[14] = ((r[2] as u32).wrapping_add((r[3] as u32))) as u64;
                r[15] = ((r[13] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[3] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[14] = ((r[15] as u32) ^ (r[14] as u32)) as u64;
                r[16] = ((r[13] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(114u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[14] = ((r[13] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[16] = ((r[14] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(508u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[15] = ((r[15] as u32) ^ (r[16] as u32)) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[16] = ((r[15] as u32).rotate_right(3)) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[16] = ((r[14] as u32).rotate_right(24)) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[11] as u32))) as u64;
                r[17] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[16] = ((r[16] as u32) ^ (r[17] as u32)) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[16] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[15] as u32) ^ (r[13] as u32)) as u64;
                r[14] = ((r[15] as u32) ^ (r[14] as u32)) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[16] as u32))) as u64;
                r[2] = ((r[13] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[3] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[4] = ((r[14] as u32).wrapping_sub((r[2] as u32))) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f3a3c4 } else { 0x102f3a444 };
                continue;
            }
            0x102f3a444 => {
                r[9] = ((r[1] as u32).rotate_right(9)) as u64;
                r[10] = (6481u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = (4294967288u32) as u64;
                r[10] = ((r[10] as u32) | !((r[2] as u32) >> 13)) as u64;
                r[11] = (4294952305u32) as u64;
                block = 0x102f3a45c;
            }
            0x102f3a45c => {
                r[12] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[3] as u32))) as u64;
                r[14] = ((r[1] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[14] as u32) ^ (r[12] as u32)) as u64;
                r[3] = ((r[13] as u32) ^ (r[12] as u32).rotate_right(20)) as u64;
                r[13] = ((r[3] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[4] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                carry = (r[10] as u32).overflowing_add(1u32).1;
                r[10] = ((r[10] as u32).wrapping_add(1u32)) as u64;
                zero = (r[10] as u32) == 0;
                block = if !carry { 0x102f3a45c } else { 0x102f3a484 };
                continue;
            }
            0x102f3a484 => {
                r[9] = ((r[1] as u32).rotate_right(6)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub(787u32)) as u64;
                r[10] = (4294951589u32) as u64;
                r[10] = ((r[3] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[2] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[1] as u32) ^ (r[3] as u32).rotate_right(13)) as u64;
                r[10] = ((r[4] as u32).rotate_right(2)) as u64;
                r[12] = (4294934921u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (4294936834u32) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[3] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[11] as u32).rotate_right(13)) as u64;
                r[13] = ((r[4] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[14] = ((r[13] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[11] as u32).rotate_right(26)) as u64;
                r[15] = (17408u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = (9521u32) as u64;
                r[15] = ((r[12] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = ((r[15] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[9] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[9] = ((r[12] as u32).rotate_right(14)) as u64;
                r[16] = ((r[14] as u32).rotate_right(21)) as u64;
                r[11] = ((r[16] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (22888u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (39381u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_sub((r[15] as u32))) as u64;
                block = if ((r[9] as u32) & (1 << 16)) == 0 {
                    0x102f40c00
                } else {
                    0x102f3a50c
                };
                continue;
            }
            0x102f3a50c => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(21)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(99u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(9)) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[8] as u32).rotate_right(9)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(9)) as u64;
                r[13] = ((r[11] as u32).rotate_right(26)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[10] as u32).rotate_right(1)) as u64;
                r[12] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                block = 0x102f40c00;
                continue;
            }
            0x102f3a574 => {
                r[8] = (((r[2] as u32) >> 21) & 7u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[10] = (30231u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (26014u32 << 16)) as u64;
                r[11] = (49104u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (33267u32 << 16)) as u64;
                r[12] = (43583u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (26302u32 << 16)) as u64;
                block = 0x102f3a59c;
            }
            0x102f3a59c => {
                r[13] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[14] = ((r[13] as u32).wrapping_add((r[3] as u32))) as u64;
                r[15] = ((r[14] as u32).wrapping_add((r[1] as u32))) as u64;
                r[16] = ((r[15] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(464u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[13] = ((r[16] as u32).wrapping_add((r[13] as u32))) as u64;
                r[16] = ((r[14] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(450u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[15] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[15] = ((r[14] as u32).wrapping_add((r[15] as u32))) as u64;
                r[14] = ((r[14] as u32) ^ (r[13] as u32).rotate_right(5)) as u64;
                r[13] = ((r[15] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[13] as u32))) as u64;
                r[16] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[17] = ((r[13] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_neg()) as u64;
                r[14] = ((r[14] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[15] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[17] as u32))) as u64;
                r[15] = ((r[16] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[14] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[1] = ((r[15] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[14] as u32).rotate_right(29)) as u64;
                r[3] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[13] = ((r[14] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[4] = ((r[13] as u32).wrapping_sub((r[3] as u32))) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f3a59c } else { 0x102f3a61c };
                continue;
            }
            0x102f3a61c => {
                r[9] = (((r[1] as u32) >> 20) & 7u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(1u32)) as u64;
                r[10] = (2315u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (50043u32 << 16)) as u64;
                block = 0x102f3a62c;
            }
            0x102f3a62c => {
                r[11] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[12] = ((r[2] as u32) ^ (r[3] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(376u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[13] = ((r[3] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[14] = ((r[12] as u32).wrapping_mul((r[10] as u32))) as u64;
                r[11] = ((r[14] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[14] = ((r[14] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(467u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32) ^ (r[14] as u32)) as u64;
                r[14] = ((r[11] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(329u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[11] as u32).rotate_right(2)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[14] as u32).rotate_right(25)) as u64;
                r[12] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[2] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[13] as u32).wrapping_sub((r[2] as u32))) as u64;
                r[3] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[4] = ((r[12] as u32) ^ (r[2] as u32)) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f3a62c } else { 0x102f3a6b0 };
                continue;
            }
            0x102f3a6b0 => {
                block = if ((r[2] as u32) & (1 << 14)) == 0 {
                    0x102f40978
                } else {
                    0x102f3a6b4
                };
                continue;
            }
            0x102f3a6b4 => {
                r[9] = ((r[3] as u32).wrapping_add((r[1] as u32))) as u64;
                r[10] = ((r[12] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(431u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[3] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[1] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(8)) as u64;
                r[13] = ((r[11] as u32).rotate_right(21)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(5)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub(2556u32)) as u64;
                r[13] = ((r[10] as u32).wrapping_sub(2350u32)) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32).rotate_right(6)) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[9] as u32).rotate_right(7)) as u64;
                r[12] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (4398u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (12247u32 << 16)) as u64;
                r[11] = ((r[10] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[12] = (56613u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (29164u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = (8923u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (36371u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[14] = ((r[11] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(46u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(503u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[1] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = (874u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (25755u32 << 16)) as u64;
                r[3] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[12] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[4] = ((r[8] as u32).wrapping_sub((r[1] as u32))) as u64;
                block = 0x102f40978;
                continue;
            }
            0x102f3a774 => {
                r[8] = ((r[1] as u32).wrapping_sub((r[2] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[9] = ((r[3] as u32).wrapping_add((r[2] as u32))) as u64;
                r[10] = (44317u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (26607u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[8] as u32) & 255u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(305u32)) as u64;
                r[11] = (4360458240u64) as u64;
                r[11] = ((r[11]).wrapping_add(1256u64)) as u64;
                r[8] =
                    (TABLE[((r[11] - 4360459496u64) / 4 + (r[8] as u32) as u64) as usize]) as u64;
                r[12] = ((r[4] as u32).wrapping_add((r[3] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[4] as u32))) as u64;
                r[10] = ((r[1] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[14] = ((r[8] as u32).rotate_right(10)) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(5)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[12] as u32).rotate_right(15)) as u64;
                r[13] = ((r[8] as u32).rotate_right(4)) as u64;
                r[14] = ((r[10] as u32).rotate_right(15)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(4)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[9] as u32).rotate_right(19)) as u64;
                r[8] = ((r[13] as u32) ^ (r[8] as u32)) as u64;
                r[10] = ((r[14] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(16)) as u64;
                r[13] = ((r[13] as u32).wrapping_add(2349u32)) as u64;
                r[14] = (4294955211u32) as u64;
                r[14] = ((r[8] as u32).wrapping_add((r[14] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[13] = (27303u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (1166u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(286u32)) as u64;
                r[13] =
                    (TABLE[((r[11] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[13] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[15] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[15] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[8] = (65359u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (14950u32 << 16)) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[15] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(377u32)) as u64;
                r[10] =
                    (TABLE[((r[11] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[14] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = (53198u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (18989u32 << 16)) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[0] = ((r[10] as u32) ^ (r[15] as u32)) as u64;
                r[10] = ((r[8] as u32) & 7u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(1u32)) as u64;
                r[11] = (56793u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (53629u32 << 16)) as u64;
                r[12] = (4882u32) as u64;
                r[13] = (4997u32) as u64;
                r[15] = (33228u32) as u64;
                r[15] = (((r[15] as u32) & 65535u32) | (35765u32 << 16)) as u64;
                r[16] = (30894u32) as u64;
                r[16] = (((r[16] as u32) & 65535u32) | (59624u32 << 16)) as u64;
                r[17] = (46966u32) as u64;
                r[17] = (((r[17] as u32) & 65535u32) | (33809u32 << 16)) as u64;
                block = 0x102f3a8a0;
            }
            0x102f3a8a0 => {
                r[0] = ((r[0] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[14] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[1] = ((r[9] as u32).rotate_right(18)) as u64;
                r[14] = ((r[0] as u32) ^ (r[14] as u32)) as u64;
                r[1] = ((r[1] as u32).wrapping_add((r[12] as u32))) as u64;
                r[2] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[0] = ((r[2] as u32) ^ (r[0] as u32)) as u64;
                r[0] = ((r[0] as u32) ^ (r[1] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[14] = ((r[0] as u32)
                    .wrapping_mul((r[15] as u32))
                    .wrapping_add((r[14] as u32))) as u64;
                r[0] = ((r[0] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[14] as u32).wrapping_add((r[9] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[0] as u32))) as u64;
                r[0] = ((r[0] as u32).wrapping_add((r[9] as u32))) as u64;
                r[0] = ((r[0] as u32).wrapping_add((r[16] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[14] as u32)) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[17] as u32))) as u64;
                r[0] = ((r[0] as u32).wrapping_add((r[9] as u32))) as u64;
                carry = (r[10] as u32) >= 1u32;
                r[10] = ((r[10] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[10] as u32) == 0;
                block = if !zero { 0x102f3a8a0 } else { 0x102f3a8f8 };
                continue;
            }
            0x102f3a8f8 => {
                r[10] = ((r[14] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[0] as u32).rotate_right(13)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[14] as u32).wrapping_add((r[8] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(1)) as u64;
                r[12] = ((r[12] as u32) ^ (r[0] as u32)) as u64;
                r[14] = ((r[11] as u32).rotate_right(9)) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32).rotate_right(1)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = (63259u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (24237u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[8] as u32).rotate_right(6)) as u64;
                r[8] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[9] as u32).rotate_right(16)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = (44386u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (16984u32 << 16)) as u64;
                r[9] = ((r[8] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = (59535u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (54517u32 << 16)) as u64;
                r[10] = ((r[11] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[12] = (47374u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (58556u32 << 16)) as u64;
                r[9] = ((r[8] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(6)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = (20315u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (11893u32 << 16)) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                block = 0x102f3a9b4;
            }
            0x102f3a9b4 => {
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                block = 0x102f3c4a8;
                continue;
            }
            0x102f3a9bc => {
                block = if ((r[2] as u32) & (1 << 19)) == 0 {
                    0x102f3a9f4
                } else {
                    0x102f3a9c0
                };
                continue;
            }
            0x102f3a9c0 => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[3] as u32).wrapping_add((r[1] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[8] as u32) ^ (r[3] as u32)) as u64;
                r[1] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[3] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[1] as u32).rotate_right(20)) as u64;
                r[10] = (4294936462u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = (4294934869u32) as u64;
                r[10] = ((r[3] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[4] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f3a9f4;
            }
            0x102f3a9f4 => {
                r[8] = ((r[3] as u32).wrapping_add((r[1] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[3] as u32).rotate_right(6)) as u64;
                r[10] = ((r[4] as u32).rotate_right(12)) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[1] as u32)) as u64;
                r[10] = ((r[4] as u32).rotate_right(28)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[3] as u32))) as u64;
                r[11] = ((r[8] as u32).rotate_right(16)) as u64;
                r[12] = (4294937200u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (4294938137u32) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[4] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[10] as u32).rotate_right(8)) as u64;
                r[13] = (19687u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (10824u32) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[8] as u32) ^ (r[13] as u32)) as u64;
                r[8] = ((r[11] as u32).rotate_right(11)) as u64;
                r[13] = ((r[12] as u32).rotate_right(10)) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = (27878u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (8296u32 << 16)) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[13] = ((r[13] as u32).wrapping_add(183u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(401u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = (22502u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (33385u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(386u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[13] = (60887u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (39351u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[12] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(492u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = (48564u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (11453u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[14] as u32).rotate_right(19)) as u64;
                r[11] = ((r[13] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(19)) as u64;
                r[13] = ((r[9] as u32).rotate_right(24)) as u64;
                r[13] = ((r[14] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[0] = ((r[13] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = (((r[9] as u32) >> 12) & 7u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(1u32)) as u64;
                r[13] = (62585u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (19634u32 << 16)) as u64;
                r[14] = (56755u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (44884u32 << 16)) as u64;
                r[15] = (12309u32) as u64;
                r[16] = (4294939724u32) as u64;
                r[17] = (19285u32) as u64;
                r[1] = (4294947480u32) as u64;
                block = 0x102f3ab34;
            }
            0x102f3ab34 => {
                r[0] = ((r[0] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[0] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[0] = ((r[0] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[2] = ((r[11] as u32) & 255u32) as u64;
                r[2] = ((r[2] as u32).wrapping_add(148u32)) as u64;
                r[2] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[2] as u32) as u64) as usize]) as u64;
                r[10] = ((r[2] as u32) ^ (r[10] as u32)) as u64;
                r[0] = ((r[10] as u32).wrapping_add((r[0] as u32))) as u64;
                r[11] = ((r[0] as u32) ^ (r[11] as u32)) as u64;
                r[2] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[2] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[2] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[0] = ((r[2] as u32) ^ (r[0] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[2] = ((r[10] as u32).rotate_right(23)) as u64;
                r[2] = ((r[2] as u32).wrapping_add((r[15] as u32))) as u64;
                r[3] = ((r[11] as u32).wrapping_add((r[16] as u32))) as u64;
                r[0] = ((r[2] as u32) ^ (r[0] as u32)) as u64;
                r[0] = ((r[0] as u32) ^ (r[3] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[2] = ((r[0] as u32).rotate_right(27)) as u64;
                r[2] = ((r[2] as u32).wrapping_add((r[17] as u32))) as u64;
                r[3] = ((r[10] as u32).wrapping_add((r[1] as u32))) as u64;
                r[11] = ((r[3] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[2] as u32)) as u64;
                r[0] = ((r[0] as u32).wrapping_add((r[10] as u32))) as u64;
                r[2] = ((r[11] as u32) & 255u32) as u64;
                r[2] = ((r[2] as u32).wrapping_add(230u32)) as u64;
                r[2] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[2] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[2] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[0] as u32)) as u64;
                r[0] = ((r[0] as u32) ^ (r[10] as u32)) as u64;
                carry = (r[12] as u32) >= 1u32;
                r[12] = ((r[12] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[12] as u32) == 0;
                block = if !zero { 0x102f3ab34 } else { 0x102f3abd0 };
                continue;
            }
            0x102f3abd0 => {
                r[12] = (4294967288u32) as u64;
                r[12] = ((r[12] as u32) | !((r[10] as u32) >> 10)) as u64;
                r[13] = (55569u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (3875u32 << 16)) as u64;
                block = 0x102f3abe0;
            }
            0x102f3abe0 => {
                r[14] = ((r[0] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[14] as u32).rotate_right(29)) as u64;
                r[15] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[16] = ((r[11] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(245u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[14] = ((r[15] as u32) ^ (r[14] as u32)) as u64;
                r[9] = ((r[16] as u32).wrapping_add((r[9] as u32))) as u64;
                r[15] = ((r[14] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[15] as u32) ^ (r[11] as u32)) as u64;
                r[0] = ((r[14] as u32).wrapping_sub((r[9] as u32))) as u64;
                carry = (r[12] as u32).overflowing_add(1u32).1;
                r[12] = ((r[12] as u32).wrapping_add(1u32)) as u64;
                zero = (r[12] as u32) == 0;
                block = if !carry { 0x102f3abe0 } else { 0x102f3ac1c };
                continue;
            }
            0x102f3ac1c => {
                r[8] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[11] as u32) ^ (r[0] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3ac28 => {
                r[9] = ((r[1] as u32).wrapping_sub((r[2] as u32))) as u64;
                r[8] = ((r[9] as u32) & 255u32) as u64;
                r[10] = ((r[8] as u32).wrapping_add(398u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[4] as u32))) as u64;
                r[11] = ((r[1] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[12] = ((r[4] as u32).wrapping_add((r[1] as u32))) as u64;
                r[13] = ((r[4] as u32).wrapping_add((r[3] as u32))) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(13)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(11)) as u64;
                r[14] = (4294951266u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294940696u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[14] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[14] = ((r[11] as u32).rotate_right(22)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32).rotate_right(10)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[15] = ((r[10] as u32).rotate_right(11)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(16)) as u64;
                r[14] = (4294959751u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[10] as u32).wrapping_sub(1762u32)) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(28)) as u64;
                r[14] = ((r[9] as u32).rotate_right(23)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[14] = ((r[10] as u32).rotate_right(7)) as u64;
                r[15] = (4294952004u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = (4294943964u32) as u64;
                r[15] = ((r[11] as u32).wrapping_add((r[15] as u32))) as u64;
                r[14] = ((r[15] as u32) ^ (r[14] as u32)) as u64;
                r[9] = ((r[14] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[12] = (37915u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (46881u32 << 16)) as u64;
                r[12] = ((r[9] as u32).wrapping_mul((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[11] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(242u32)) as u64;
                r[9] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[13] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(228u32)) as u64;
                r[9] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[13] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[10] as u32) ^ (r[14] as u32)) as u64;
                block = if ((r[9] as u32) & (1 << 10)) == 0 {
                    0x102f3ae00
                } else {
                    0x102f3ad58
                };
                continue;
            }
            0x102f3ad58 => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(4)) as u64;
                r[14] = (4294945760u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294943249u32) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[14] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[13] = (60095u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (19662u32 << 16)) as u64;
                r[11] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[13] = (57236u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (57701u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[13] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(502u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(318u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[8] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = (62965u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (43107u32 << 16)) as u64;
                r[11] = ((r[8] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[8] as u32).rotate_right(23)) as u64;
                r[12] = ((r[10] as u32).rotate_right(2)) as u64;
                r[13] = ((r[11] as u32).rotate_right(12)) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                block = 0x102f3ae00;
            }
            0x102f3ae00 => {
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f3b760;
                continue;
            }
            0x102f3ae08 => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[1] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[3] as u32)) as u64;
                r[11] = ((r[8] as u32).rotate_right(7)) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                zero = ((r[2] as u32) & 256u32) == 0;
                r[9] = (if zero { (r[1] as u32) } else { (r[10] as u32) }) as u64;
                r[10] = (if zero { (r[3] as u32) } else { (r[8] as u32) }) as u64;
                r[11] = (if zero { (r[4] as u32) } else { (r[11] as u32) }) as u64;
                r[8] = (((r[9] as u32) >> 16) & 7u32) as u64;
                r[12] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[13] = (29523u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (20642u32 << 16)) as u64;
                r[14] = (2373u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (26608u32 << 16)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                block = 0x102f3ae5c;
            }
            0x102f3ae5c => {
                r[11] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[15] = ((r[2] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[16] = ((r[11] as u32).rotate_right(12)) as u64;
                r[10] = ((r[16] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[2] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[16] = ((r[10] as u32).rotate_right(16)) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[16] = ((r[15] as u32).rotate_right(17)) as u64;
                r[11] = ((r[16] as u32).wrapping_add((r[11] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[10] as u32))) as u64;
                r[16] = ((r[11] as u32).wrapping_add((r[15] as u32))) as u64;
                r[10] = ((r[16] as u32) ^ (r[10] as u32)) as u64;
                r[16] = ((r[15] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[16] as u32)) as u64;
                r[16] = ((r[10] as u32).wrapping_mul((r[14] as u32))) as u64;
                r[2] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[15] = ((r[2] as u32) & 255u32) as u64;
                r[15] = ((r[15] as u32).wrapping_add(28u32)) as u64;
                r[15] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[15] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32) ^ (r[15] as u32)) as u64;
                carry = (r[12] as u32) >= 1u32;
                r[12] = ((r[12] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[12] as u32) == 0;
                block = if !zero { 0x102f3ae5c } else { 0x102f3aec0 };
                continue;
            }
            0x102f3aec0 => {
                r[12] = (((r[2] as u32) >> 10) & 7u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(1u32)) as u64;
                block = 0x102f3aec8;
            }
            0x102f3aec8 => {
                r[11] = ((r[11] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(252u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(343u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(31)) as u64;
                r[14] = ((r[9] as u32).rotate_right(10)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(11)) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                carry = (r[12] as u32) >= 1u32;
                r[12] = ((r[12] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[12] as u32) == 0;
                block = if !zero { 0x102f3aec8 } else { 0x102f3af30 };
                continue;
            }
            0x102f3af30 => {
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(90u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[12] = ((r[2] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(433u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(4)) as u64;
                r[14] = ((r[10] as u32).rotate_right(7)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32).rotate_right(13)) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(14)) as u64;
                r[14] = ((r[11] as u32).rotate_right(12)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(4)) as u64;
                r[14] = ((r[12] as u32).rotate_right(15)) as u64;
                r[15] = ((r[9] as u32).rotate_right(10)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[9] as u32).rotate_right(19)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(16)) as u64;
                r[14] = (22791u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (25082u32) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[14] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = (24871u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (20578u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(174u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = (43001u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (34166u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(378u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[12] = (62927u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (34362u32 << 16)) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                block = 0x102f3c220;
                continue;
            }
            0x102f3b03c => {
                r[8] = ((r[2] as u32).wrapping_add((r[1] as u32))) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[3] as u32))) as u64;
                r[10] = ((r[3] as u32) ^ (r[2] as u32)) as u64;
                r[8] = ((r[4] as u32).rotate_right(16)) as u64;
                r[11] = ((r[3] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[12] = ((r[12] as u32).wrapping_add(126u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32) ^ (r[4] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(70u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(497u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (42938u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (46840u32 << 16)) as u64;
                r[10] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(5)) as u64;
                r[14] = (14588u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294941027u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(11)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (12575u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (18021u32 << 16)) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = (37213u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (41004u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = (25051u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (45043u32 << 16)) as u64;
                r[13] = ((r[12] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(37u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(184u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(128u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[14] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[15] = ((r[12] as u32) & 255u32) as u64;
                r[15] = ((r[15] as u32).wrapping_add(46u32)) as u64;
                r[15] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[15] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[15] as u32))) as u64;
                r[12] = ((r[14] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(250u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = (61970u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (26717u32 << 16)) as u64;
                r[13] = ((r[12] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(15)) as u64;
                r[14] = (4294952620u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[11] as u32).wrapping_sub(2986u32)) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(20)) as u64;
                r[14] = (4294956904u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4740u32) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[14] as u32)) as u64;
                r[13] = ((r[9] as u32).rotate_right(9)) as u64;
                r[14] = ((r[10] as u32).rotate_right(14)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(3)) as u64;
                r[13] = ((r[13] as u32).wrapping_add(3519u32)) as u64;
                r[14] = (22242u32) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[14] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(24)) as u64;
                r[14] = (4294962855u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (12496u32) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[9] as u32).rotate_right(3)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(51u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = (51064u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (2687u32 << 16)) as u64;
                r[12] = ((r[9] as u32)
                    .wrapping_mul((r[14] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[13] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(219u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f3c4a8;
                continue;
            }
            0x102f3b298 => {
                r[8] = (((r[2] as u32) >> 5) & 7u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                block = 0x102f3b2a8;
            }
            0x102f3b2a8 => {
                r[10] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[11] = ((r[3] as u32).rotate_right(24)) as u64;
                r[12] = ((r[10] as u32).rotate_right(1)) as u64;
                r[11] = ((r[1] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[3] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[1] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[3] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[1] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(423u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[4] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f3b2a8 } else { 0x102f3b2e4 };
                continue;
            }
            0x102f3b2e4 => {
                block = if ((r[1] as u32) & (1 << 15)) == 0 {
                    0x102f3b338
                } else {
                    0x102f3b2e8
                };
                continue;
            }
            0x102f3b2e8 => {
                r[9] = ((r[1] as u32) ^ (r[4] as u32)) as u64;
                r[10] = ((r[3] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(171u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[2] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[12] = (10806u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (6290u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[2] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[3] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[2] as u32).rotate_right(17)) as u64;
                r[11] = (16988u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (4294943888u32) as u64;
                r[11] = ((r[3] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[4] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                block = 0x102f3b338;
            }
            0x102f3b338 => {
                r[9] = (((r[2] as u32) >> 7) & 7u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(1u32)) as u64;
                r[10] = (26814u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (17738u32 << 16)) as u64;
                r[11] = (35377u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (49035u32 << 16)) as u64;
                r[12] = (56463u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (50580u32 << 16)) as u64;
                block = 0x102f3b358;
            }
            0x102f3b358 => {
                r[13] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[14] = ((r[1] as u32).wrapping_add((r[3] as u32))) as u64;
                r[15] = ((r[13] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[3] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[14] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[15] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[14] = ((r[15] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[14] as u32))) as u64;
                r[16] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[15] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[16] = ((r[15] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(262u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[1] = ((r[14] as u32).wrapping_add((r[16] as u32))) as u64;
                r[3] = ((r[15] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[14] = ((r[1] as u32).rotate_right(16)) as u64;
                r[4] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f3b358 } else { 0x102f3b3b0 };
                continue;
            }
            0x102f3b3b0 => {
                block = if ((r[1] as u32) & (1 << 20)) == 0 {
                    0x102f3b42c
                } else {
                    0x102f3b3b4
                };
                continue;
            }
            0x102f3b3b4 => {
                r[9] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[10] = (48906u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (33276u32 << 16)) as u64;
                r[10] = ((r[3] as u32).wrapping_mul((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[2] as u32)) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(481u32)) as u64;
                r[11] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[12] = ((r[3] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[12] as u32).rotate_right(29)) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(20)) as u64;
                r[13] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[12] = (4412u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (21619u32 << 16)) as u64;
                r[12] = ((r[9] as u32).wrapping_mul((r[12] as u32))) as u64;
                r[2] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[3] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = (((r[2] as u32) >> 1) | ((r[10] as u32) << 31)) as u64;
                r[4] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                block = 0x102f3b42c;
            }
            0x102f3b42c => {
                r[9] = ((r[1] as u32).wrapping_sub((r[2] as u32))) as u64;
                r[10] = ((r[3] as u32).rotate_right(25)) as u64;
                r[10] = ((r[2] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[4] as u32).rotate_right(4)) as u64;
                r[12] = ((r[9] as u32).rotate_right(20)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[3] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[4] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(6)) as u64;
                r[13] = ((r[13] as u32).wrapping_sub(1828u32)) as u64;
                r[14] = ((r[11] as u32).wrapping_add(3532u32)) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = (36989u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (49346u32 << 16)) as u64;
                r[13] = ((r[12] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(166u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (9838u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (55312u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(370u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(356u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(335u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                block = 0x102f3ea54;
                continue;
            }
            0x102f3b4e0 => {
                r[8] = ((r[2] as u32) ^ (r[1] as u32)) as u64;
                r[9] = ((r[3] as u32).rotate_right(11)) as u64;
                r[10] = (11923u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = (4294937083u32) as u64;
                r[10] = ((r[4] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[2] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[4] as u32) ^ (r[3] as u32)) as u64;
                r[11] = ((r[8] as u32) ^ (r[4] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = (37896u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (58269u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[8] as u32).wrapping_add(264u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[13] = (22740u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (34415u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (64395u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (984u32 << 16)) as u64;
                r[12] = ((r[9] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32).rotate_right(13)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(5)) as u64;
                r[14] = ((r[10] as u32).rotate_right(25)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = (4294955756u32) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = ((r[11] as u32).wrapping_add(635u32)) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(27)) as u64;
                r[14] = (4294962734u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (10938u32) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32).rotate_right(25)) as u64;
                r[13] = ((r[10] as u32).rotate_right(25)) as u64;
                r[14] = ((r[11] as u32).rotate_right(1)) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(12u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(216u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(4)) as u64;
                r[14] = (25841u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294941959u32) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[14] = ((r[12] as u32).rotate_right(24)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[9] as u32).rotate_right(4)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[9] as u32).rotate_right(10)) as u64;
                r[11] = ((r[13] as u32).rotate_right(7)) as u64;
                r[12] = (31792u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (4294949715u32) as u64;
                r[12] = ((r[14] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(18)) as u64;
                r[12] = ((r[14] as u32).wrapping_sub((r[12] as u32))) as u64;
                block = if ((r[9] as u32) & (1 << 5)) == 0 {
                    0x102f3b6f4
                } else {
                    0x102f3b65c
                };
                continue;
            }
            0x102f3b65c => {
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(10)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (3595u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (25363u32 << 16)) as u64;
                r[13] = ((r[12] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = (56807u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (63001u32 << 16)) as u64;
                r[13] = ((r[11] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(15)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(4)) as u64;
                r[14] = (4294935314u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294952983u32) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(3)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(139u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(103u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (30908u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (3460u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                block = 0x102f3b6f4;
            }
            0x102f3b6f4 => {
                r[13] = (((r[10] as u32) >> 19) & 7u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(1u32)) as u64;
                r[14] = (40514u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (7037u32 << 16)) as u64;
                block = 0x102f3b704;
            }
            0x102f3b704 => {
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[15] = ((r[12] as u32).wrapping_mul((r[14] as u32))) as u64;
                r[11] = ((r[15] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[15] = ((r[11] as u32).rotate_right(7)) as u64;
                r[16] = ((r[12] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(377u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[9] = ((r[15] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[15] = ((r[9] as u32) & 255u32) as u64;
                r[15] = ((r[15] as u32).wrapping_add(194u32)) as u64;
                r[15] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[15] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[15] as u32))) as u64;
                carry = (r[13] as u32) >= 1u32;
                r[13] = ((r[13] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[13] as u32) == 0;
                block = if !zero { 0x102f3b704 } else { 0x102f3b75c };
                continue;
            }
            0x102f3b75c => {
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                block = 0x102f3b760;
            }
            0x102f3b760 => {
                r[8] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3b768 => {
                r[8] = (((r[2] as u32) >> 3) & 7u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[10] = (12341u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (11149u32 << 16)) as u64;
                block = 0x102f3b780;
            }
            0x102f3b780 => {
                r[11] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[12] = ((r[3] as u32).rotate_right(31)) as u64;
                r[13] = ((r[11] as u32).rotate_right(11)) as u64;
                r[12] = ((r[1] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[3] as u32))) as u64;
                r[14] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[14] = ((r[14] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(471u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[14] = ((r[13] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[14] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(480u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[12] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[14] = ((r[13] as u32).rotate_right(31)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[13] = ((r[11] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[14] = ((r[11] as u32).rotate_right(4)) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[1] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[3] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[1] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(86u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[4] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f3b780 } else { 0x102f3b80c };
                continue;
            }
            0x102f3b80c => {
                r[9] = (4294967288u32) as u64;
                r[9] = ((r[9] as u32) | !((r[1] as u32) >> 12)) as u64;
                r[10] = (8539u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (8864u32 << 16)) as u64;
                block = 0x102f3b81c;
            }
            0x102f3b81c => {
                r[11] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[12] = ((r[3] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[2] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[3] = ((r[12] as u32).wrapping_add((r[3] as u32))) as u64;
                r[2] = ((r[3] as u32) ^ (r[12] as u32)) as u64;
                r[4] = ((r[2] as u32) ^ (r[11] as u32)) as u64;
                carry = (r[9] as u32).overflowing_add(1u32).1;
                r[9] = ((r[9] as u32).wrapping_add(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !carry { 0x102f3b81c } else { 0x102f3b83c };
                continue;
            }
            0x102f3b83c => {
                r[9] = (((r[2] as u32) >> 5) & 7u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(1u32)) as u64;
                r[10] = (4294937190u32) as u64;
                r[11] = (4294940751u32) as u64;
                r[12] = (45686u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (58489u32 << 16)) as u64;
                r[13] = (4635u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (16812u32 << 16)) as u64;
                block = 0x102f3b85c;
            }
            0x102f3b85c => {
                r[14] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[15] = ((r[1] as u32) ^ (r[3] as u32)) as u64;
                r[16] = ((r[15] as u32).rotate_right(20)) as u64;
                r[17] = ((r[3] as u32) ^ (r[14] as u32).rotate_right(9)) as u64;
                r[0] = ((r[17] as u32).rotate_right(11)) as u64;
                r[14] = ((r[16] as u32).wrapping_add((r[14] as u32))) as u64;
                r[16] = ((r[17] as u32).rotate_right(21)) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[0] as u32))) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[10] as u32))) as u64;
                r[0] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[16] = ((r[0] as u32) ^ (r[16] as u32)) as u64;
                r[15] = ((r[16] as u32).wrapping_add((r[15] as u32))) as u64;
                r[16] = ((r[14] as u32).wrapping_add((r[17] as u32))) as u64;
                r[14] = ((r[14] as u32) ^ (r[15] as u32).rotate_right(14)) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[14] as u32))) as u64;
                r[15] = ((r[16] as u32).wrapping_add((r[15] as u32))) as u64;
                r[16] = ((r[15] as u32).wrapping_add((r[16] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[12] as u32))) as u64;
                r[16] = ((r[16] as u32) ^ (r[14] as u32)) as u64;
                r[17] = ((r[15] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(415u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[17] = ((r[16] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(400u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[13] as u32))) as u64;
                r[17] = ((r[15] as u32).rotate_right(19)) as u64;
                r[0] = ((r[16] as u32).rotate_right(1)) as u64;
                r[14] = ((r[17] as u32).wrapping_add((r[14] as u32))) as u64;
                r[1] = ((r[0] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = ((r[14] as u32).rotate_right(22)) as u64;
                r[17] = ((r[1] as u32).rotate_right(2)) as u64;
                r[3] = ((r[16] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[15] = ((r[3] as u32).rotate_right(2)) as u64;
                r[14] = ((r[17] as u32).wrapping_add((r[14] as u32))) as u64;
                r[4] = ((r[14] as u32).wrapping_add((r[15] as u32))) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f3b85c } else { 0x102f3b908 };
                continue;
            }
            0x102f3b908 => {
                r[9] = ((r[1] as u32).wrapping_add((r[2] as u32))) as u64;
                r[10] = ((r[1] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[11] = ((r[4] as u32).rotate_right(29)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[4] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(10)) as u64;
                r[12] = ((r[3] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(254u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[8] = ((r[4] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = (41263u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (59533u32 << 16)) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                block = 0x102f3ec58;
                continue;
            }
            0x102f3b954 => {
                block = if ((r[2] as u32) & (1 << 2)) == 0 {
                    0x102f3ba14
                } else {
                    0x102f3b958
                };
                continue;
            }
            0x102f3b958 => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[3] as u32).rotate_right(9)) as u64;
                r[10] = ((r[8] as u32).rotate_right(21)) as u64;
                r[9] = ((r[1] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[8] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[8] as u32) ^ (r[3] as u32)) as u64;
                r[11] = (16440u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (38589u32 << 16)) as u64;
                r[9] = ((r[10] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[9] as u32).rotate_right(19)) as u64;
                r[11] = (4252u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (21146u32) as u64;
                r[11] = ((r[3] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[10] = (1284u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (14735u32 << 16)) as u64;
                r[10] = ((r[3] as u32).wrapping_mul((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[8] as u32) & 255u32) as u64;
                r[11] = (4360458240u64) as u64;
                r[11] = ((r[11]).wrapping_add(1256u64)) as u64;
                r[10] = ((r[10] as u32).wrapping_add(301u32)) as u64;
                r[10] =
                    (TABLE[((r[11] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[3] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(31)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[8] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(183u32)) as u64;
                r[11] =
                    (TABLE[((r[11] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[11] = (56076u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (44584u32 << 16)) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[1] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[10] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[1] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = (47799u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (57803u32 << 16)) as u64;
                r[10] = ((r[9] as u32).wrapping_mul((r[10] as u32))) as u64;
                r[3] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[4] = ((r[9] as u32).wrapping_sub((r[1] as u32))) as u64;
                block = 0x102f3ba14;
            }
            0x102f3ba14 => {
                r[8] = ((r[1] as u32) & 255u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(59u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[9] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[2] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[3] as u32) ^ (r[1] as u32)) as u64;
                r[11] = ((r[3] as u32).wrapping_sub((r[4] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = (10134u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (21314u32 << 16)) as u64;
                r[12] = ((r[9] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[4] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(23)) as u64;
                r[14] = (18783u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294958144u32) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[14] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(3)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(14)) as u64;
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[14] = (4294945713u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (23831u32) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(201u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(145u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (31506u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (1839u32 << 16)) as u64;
                r[13] = ((r[12] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[15] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[9] = (19182u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (39477u32 << 16)) as u64;
                r[9] = ((r[11] as u32)
                    .wrapping_mul((r[9] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[16] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[17] = ((r[12] as u32) ^ (r[15] as u32)) as u64;
                r[10] = (4294967288u32) as u64;
                r[10] = ((r[10] as u32) | !((r[9] as u32) >> 23)) as u64;
                r[11] = (4294959631u32) as u64;
                r[12] = (28707u32) as u64;
                r[13] = (4294952909u32) as u64;
                r[14] = (7137u32) as u64;
                block = 0x102f3bb10;
            }
            0x102f3bb10 => {
                r[17] = ((r[17] as u32) ^ (r[9] as u32)) as u64;
                r[0] = ((r[16] as u32).rotate_right(8)) as u64;
                r[1] = ((r[17] as u32).rotate_right(27)) as u64;
                r[0] = ((r[1] as u32).wrapping_add((r[0] as u32))) as u64;
                r[15] = ((r[0] as u32) ^ (r[15] as u32)) as u64;
                r[16] = ((r[17] as u32) ^ (r[16] as u32)) as u64;
                r[17] = ((r[17] as u32) ^ (r[15] as u32).rotate_right(8)) as u64;
                r[0] = ((r[16] as u32).rotate_right(31)) as u64;
                r[1] = ((r[17] as u32).rotate_right(10)) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[0] = ((r[15] as u32).rotate_right(22)) as u64;
                r[16] = ((r[0] as u32).wrapping_add((r[16] as u32))) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[1] as u32))) as u64;
                r[17] = ((r[17] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[15] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                r[0] = ((r[17] as u32) & 255u32) as u64;
                r[1] = ((r[0] as u32).wrapping_add(461u32)) as u64;
                r[1] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[1] as u32) as u64) as usize]) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[15] = ((r[17] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[16] = ((r[15] as u32) ^ (r[16] as u32)) as u64;
                r[0] = ((r[0] as u32).wrapping_add(277u32)) as u64;
                r[0] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[0] as u32) as u64) as usize]) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[17] = ((r[16] as u32) ^ (r[17] as u32)) as u64;
                r[0] = ((r[15] as u32).rotate_right(7)) as u64;
                r[0] = ((r[0] as u32).wrapping_add((r[11] as u32))) as u64;
                r[1] = ((r[17] as u32).wrapping_add((r[12] as u32))) as u64;
                r[0] = ((r[1] as u32) ^ (r[0] as u32)) as u64;
                r[16] = ((r[0] as u32).wrapping_add((r[16] as u32))) as u64;
                r[0] = ((r[17] as u32) ^ (r[15] as u32)) as u64;
                r[15] = ((r[17] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[17] = ((r[15] as u32).rotate_right(30)) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[13] as u32))) as u64;
                r[1] = ((r[16] as u32).wrapping_add((r[14] as u32))) as u64;
                r[0] = ((r[1] as u32) ^ (r[0] as u32)) as u64;
                r[17] = ((r[0] as u32) ^ (r[17] as u32)) as u64;
                carry = (r[10] as u32).overflowing_add(1u32).1;
                r[10] = ((r[10] as u32).wrapping_add(1u32)) as u64;
                zero = (r[10] as u32) == 0;
                block = if !carry { 0x102f3bb10 } else { 0x102f3bbb4 };
                continue;
            }
            0x102f3bbb4 => {
                r[8] = ((r[15] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[17] as u32) ^ (r[16] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3bbc0 => {
                block = if ((r[2] as u32) & (1 << 2)) == 0 {
                    0x102f3bc7c
                } else {
                    0x102f3bbc4
                };
                continue;
            }
            0x102f3bbc4 => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(101u32)) as u64;
                r[10] = (4360458240u64) as u64;
                r[10] = ((r[10]).wrapping_add(1256u64)) as u64;
                r[9] =
                    (TABLE[((r[10] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[10] = ((r[1] as u32) ^ (r[3] as u32).rotate_right(6)) as u64;
                r[9] = ((r[9] as u32) ^ (r[3] as u32)) as u64;
                r[11] = (18365u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (43221u32 << 16)) as u64;
                r[8] = ((r[10] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = (59495u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (50212u32 << 16)) as u64;
                r[9] = ((r[8] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(15)) as u64;
                r[12] = (4294962511u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (4294935547u32) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).rotate_right(17)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[8] as u32).rotate_right(19)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = (58340u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (31253u32 << 16)) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[8] as u32).rotate_right(7)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[8] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[1] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[3] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[1] as u32).rotate_right(8)) as u64;
                r[10] = ((r[3] as u32).rotate_right(24)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[4] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                block = 0x102f3bc7c;
            }
            0x102f3bc7c => {
                block = if ((r[1] as u32) & (1 << 10)) == 0 {
                    0x102f3bd28
                } else {
                    0x102f3bc80
                };
                continue;
            }
            0x102f3bc80 => {
                r[8] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[9] = ((r[3] as u32).wrapping_add((r[2] as u32))) as u64;
                r[10] = (11639u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (5272u32 << 16)) as u64;
                r[10] = ((r[8] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[3] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[8] as u32).rotate_right(21)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[9] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(299u32)) as u64;
                r[12] = (4360458240u64) as u64;
                r[12] = ((r[12]).wrapping_add(1256u64)) as u64;
                r[11] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[8] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(284u32)) as u64;
                r[11] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(488u32)) as u64;
                r[11] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[8] as u32).rotate_right(22)) as u64;
                r[12] = ((r[9] as u32).rotate_right(15)) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (58154u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (48340u32 << 16)) as u64;
                r[8] = ((r[9] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[2] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[8] as u32).wrapping_sub((r[2] as u32))) as u64;
                r[10] = (4037u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (18433u32 << 16)) as u64;
                r[3] = ((r[9] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[4] = ((r[3] as u32).wrapping_add((r[8] as u32))) as u64;
                block = 0x102f3bd28;
            }
            0x102f3bd28 => {
                r[9] = ((r[1] as u32) ^ (r[2] as u32).rotate_right(7)) as u64;
                r[11] = ((r[4] as u32).wrapping_add((r[3] as u32))) as u64;
                r[8] = ((r[9] as u32) & 255u32) as u64;
                r[10] = ((r[8] as u32).wrapping_add(389u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[2] as u32))) as u64;
                r[13] = ((r[10] as u32) ^ (r[4] as u32)) as u64;
                r[10] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[12] as u32) ^ (r[11] as u32).rotate_right(30)) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[10] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(81u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = (((r[9] as u32) >> 3) & 7u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(1u32)) as u64;
                block = 0x102f3bd70;
            }
            0x102f3bd70 => {
                r[13] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[14] = ((r[11] as u32).rotate_right(8)) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[14] = ((r[13] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(266u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[11] = ((r[14] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                carry = (r[12] as u32) >= 1u32;
                r[12] = ((r[12] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[12] as u32) == 0;
                block = if !zero { 0x102f3bd70 } else { 0x102f3bda8 };
                continue;
            }
            0x102f3bda8 => {
                r[8] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f3fc40;
                continue;
            }
            0x102f3bdb0 => {
                r[8] = ((r[1] as u32).wrapping_sub((r[2] as u32))) as u64;
                r[9] = (48954u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (11226u32 << 16)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[4] as u32).rotate_right(23)) as u64;
                r[10] = ((r[3] as u32).wrapping_add((r[2] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[3] as u32))) as u64;
                r[11] = ((r[8] as u32).rotate_right(2)) as u64;
                r[12] = ((r[10] as u32).rotate_right(4)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[4] as u32)) as u64;
                r[12] = ((r[10] as u32).rotate_right(15)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(25)) as u64;
                r[13] = ((r[8] as u32).rotate_right(25)) as u64;
                r[14] = ((r[10] as u32).rotate_right(20)) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[9] as u32).rotate_right(16)) as u64;
                r[13] = ((r[11] as u32).rotate_right(29)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = (34620u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (24904u32 << 16)) as u64;
                r[8] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[8] as u32).wrapping_add(337u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(29)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(120u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(14)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(84u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32).rotate_right(20)) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(344u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(288u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(18)) as u64;
                r[14] = (30331u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[12] as u32).wrapping_add(1898u32)) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32).rotate_right(1)) as u64;
                r[13] = (22612u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (28067u32 << 16)) as u64;
                r[13] = ((r[9] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[12] as u32).rotate_right(23)) as u64;
                r[10] = (4294945020u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = (19957u32) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[13] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(202u32)) as u64;
                r[11] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[15] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[14] as u32).rotate_right(10)) as u64;
                r[11] = (4294956237u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (4294936641u32) as u64;
                r[11] = ((r[15] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[13] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(12)) as u64;
                r[11] = ((r[15] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub(4081u32)) as u64;
                r[13] = (4294946944u32) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[15] as u32).wrapping_sub((r[12] as u32))) as u64;
                block = if ((r[9] as u32) & (1 << 22)) != 0 {
                    0x102f40984
                } else {
                    0x102f3bf60
                };
                continue;
            }
            0x102f3bf60 => {
                r[13] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                block = 0x102f409c0;
                continue;
            }
            0x102f3bf68 => {
                block = if ((r[2] as u32) & (1 << 0)) == 0 {
                    0x102f3bff0
                } else {
                    0x102f3bf6c
                };
                continue;
            }
            0x102f3bf6c => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[3] as u32).rotate_right(22)) as u64;
                r[10] = ((r[8] as u32).rotate_right(22)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[1] as u32))) as u64;
                r[11] = ((r[9] as u32).rotate_right(20)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[3] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(22)) as u64;
                r[12] = (31989u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (16663u32) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[8] as u32).rotate_right(10)) as u64;
                r[12] = ((r[9] as u32).rotate_right(1)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[9] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(382u32)) as u64;
                r[12] = (4360458240u64) as u64;
                r[12] = ((r[12]).wrapping_add(1256u64)) as u64;
                r[11] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[12] = ((r[8] as u32).rotate_right(4)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[1] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[10] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[3] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[4] = ((r[8] as u32) ^ (r[1] as u32)) as u64;
                block = 0x102f3bff0;
            }
            0x102f3bff0 => {
                block = if ((r[1] as u32) & (1 << 31)) == 0 {
                    0x102f3c0cc
                } else {
                    0x102f3bff4
                };
                continue;
            }
            0x102f3bff4 => {
                r[8] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[9] = ((r[3] as u32) ^ (r[2] as u32)) as u64;
                r[10] = ((r[3] as u32) ^ (r[8] as u32).rotate_right(7)) as u64;
                r[11] = ((r[9] as u32).rotate_right(7)) as u64;
                r[12] = (24766u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (10186u32) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[8] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(346u32)) as u64;
                r[12] = (4360458240u64) as u64;
                r[12] = ((r[12]).wrapping_add(1256u64)) as u64;
                r[11] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = (17825u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (21407u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[8] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(38u32)) as u64;
                r[11] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = (7239u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (1475u32 << 16)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = (33153u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (1517u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[8] as u32).rotate_right(6)) as u64;
                r[12] = ((r[9] as u32).rotate_right(3)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[9] as u32).rotate_right(28)) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[8] as u32).rotate_right(9)) as u64;
                r[12] = (4294946895u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (7725u32) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[9] as u32).rotate_right(11)) as u64;
                r[12] = ((r[10] as u32).rotate_right(2)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[2] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[3] = ((r[10] as u32) ^ (r[8] as u32).rotate_right(20)) as u64;
                r[4] = ((r[8] as u32).wrapping_add((r[2] as u32))) as u64;
                block = 0x102f3c0cc;
            }
            0x102f3c0cc => {
                r[8] = ((r[2] as u32).wrapping_add((r[1] as u32))) as u64;
                r[9] = ((r[3] as u32).wrapping_add((r[2] as u32))) as u64;
                r[10] = ((r[4] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[10] as u32) ^ (r[3] as u32)) as u64;
                r[12] = (13636u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (47242u32 << 16)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).rotate_right(31)) as u64;
                r[14] = (4294941469u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (15062u32) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[14] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[13] as u32).rotate_right(14)) as u64;
                r[12] = (4294955380u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (32563u32) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32) ^ (r[8] as u32).rotate_right(2)) as u64;
                r[9] = (58790u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (44198u32 << 16)) as u64;
                r[9] = ((r[11] as u32).wrapping_mul((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[10] = ((r[13] as u32).rotate_right(2)) as u64;
                r[8] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[9] as u32).rotate_right(18)) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                block = if ((r[8] as u32) & (1 << 1)) == 0 {
                    0x102f3c220
                } else {
                    0x102f3c164
                };
                continue;
            }
            0x102f3c164 => {
                r[11] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[10] as u32).rotate_right(19)) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[12] = (26384u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (10527u32 << 16)) as u64;
                r[11] = ((r[9] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[12] = (14008u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (58001u32 << 16)) as u64;
                r[9] = ((r[10] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(19)) as u64;
                r[13] = (24694u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294960073u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(29)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = (53644u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (63996u32 << 16)) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[10] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(276u32)) as u64;
                r[13] = (4360458240u64) as u64;
                r[13] = ((r[13]).wrapping_add(1256u64)) as u64;
                r[12] =
                    (TABLE[((r[13] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = (41321u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (36098u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[9] as u32).rotate_right(2)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = (45367u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (11679u32 << 16)) as u64;
                r[12] = ((r[11] as u32).wrapping_mul((r[12] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f3c220;
            }
            0x102f3c220 => {
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                block = 0x102f40504;
                continue;
            }
            0x102f3c228 => {
                r[8] = ((r[2] as u32) & 255u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(288u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[9] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[10] = ((r[3] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(480u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[1] as u32)) as u64;
                r[10] = ((r[2] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[4] as u32) ^ (r[3] as u32)) as u64;
                r[12] = ((r[9] as u32) ^ (r[4] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(20)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_sub(2990u32)) as u64;
                r[14] = (4294949803u32) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[9] as u32).rotate_right(31)) as u64;
                r[14] = ((r[10] as u32).rotate_right(1)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(12)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[13] = (991u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (20431u32 << 16)) as u64;
                r[13] = ((r[11] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[14] = ((r[9] as u32).rotate_right(30)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(429u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[14] = ((r[11] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[10] as u32).rotate_right(6)) as u64;
                r[13] = ((r[14] as u32).rotate_right(7)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[14] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[12] as u32).rotate_right(26)) as u64;
                r[13] = (4294936404u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (8257u32) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[14] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                block = if ((r[9] as u32) & (1 << 20)) == 0 {
                    0x102f3c3a4
                } else {
                    0x102f3c304
                };
                continue;
            }
            0x102f3c304 => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(447u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[13] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(139u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[13] = ((r[11] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(2)) as u64;
                r[14] = ((r[11] as u32).rotate_right(10)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(24)) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(22)) as u64;
                r[14] = (4294956273u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (20889u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[14] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[11] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[10] as u32).rotate_right(4)) as u64;
                r[11] = ((r[11] as u32).wrapping_add(3913u32)) as u64;
                r[14] = (4294940151u32) as u64;
                r[14] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[14] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(10)) as u64;
                r[14] = (7172u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294947877u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[13] as u32).wrapping_sub((r[12] as u32))) as u64;
                block = 0x102f3c3a4;
            }
            0x102f3c3a4 => {
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(27)) as u64;
                r[13] = ((r[13] as u32).wrapping_sub(2538u32)) as u64;
                r[14] = (4294947487u32) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[14] = ((r[9] as u32).rotate_right(15)) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(31)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(28)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = (61927u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (30800u32 << 16)) as u64;
                r[11] = ((r[10] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(18)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[14] = (4294958035u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (24157u32) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[14] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(16)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(336u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(4)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(153u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = (43246u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (40730u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(97u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32).rotate_right(28)) as u64;
                r[13] = ((r[8] as u32).rotate_right(14)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[12] as u32).rotate_right(27)) as u64;
                r[13] = (4294935195u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (16156u32) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[10] as u32).rotate_right(29)) as u64;
                block = 0x102f3c4a8;
            }
            0x102f3c4a8 => {
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3c4b0 => {
                r[8] = ((r[2] as u32).wrapping_add((r[1] as u32))) as u64;
                r[9] = ((r[3] as u32).wrapping_add((r[2] as u32))) as u64;
                r[10] = ((r[3] as u32).wrapping_sub((r[4] as u32))) as u64;
                r[11] = ((r[8] as u32) ^ (r[4] as u32)) as u64;
                r[12] = ((r[9] as u32).rotate_right(8)) as u64;
                r[13] = ((r[10] as u32).rotate_right(12)) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[13] = ((r[13] as u32).wrapping_add(13u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[14] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[9] as u32).rotate_right(21)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[14] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[9] = ((r[10] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(439u32)) as u64;
                r[9] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[14] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                block = if ((r[9] as u32) & (1 << 29)) == 0 {
                    0x102f3c568
                } else {
                    0x102f3c520
                };
                continue;
            }
            0x102f3c520 => {
                r[13] = ((r[10] as u32).rotate_right(16)) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[14] = (21324u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (13173u32) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(14)) as u64;
                r[14] = ((r[11] as u32).rotate_right(10)) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = (28366u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (28973u32 << 16)) as u64;
                r[11] = ((r[10] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                block = 0x102f3c568;
            }
            0x102f3c568 => {
                r[13] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[14] = ((r[12] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(292u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[14] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = (44989u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (11583u32 << 16)) as u64;
                r[11] = ((r[9] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(21)) as u64;
                r[12] = ((r[13] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[14] = ((r[12] as u32).rotate_right(21)) as u64;
                r[15] = (19535u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = (4294954030u32) as u64;
                r[15] = ((r[10] as u32).wrapping_add((r[15] as u32))) as u64;
                r[14] = ((r[14] as u32) ^ (r[15] as u32)) as u64;
                r[17] = ((r[14] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[10] as u32).rotate_right(21)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub(779u32)) as u64;
                r[15] = (8439u32) as u64;
                r[15] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[15] as u32)) as u64;
                r[13] = ((r[13] as u32).rotate_right(19)) as u64;
                r[16] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[17] as u32).rotate_right(1)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[15] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[16] as u32).rotate_right(20)) as u64;
                r[11] = ((r[9] as u32).rotate_right(31)) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[17] = ((r[10] as u32) ^ (r[17] as u32)) as u64;
                r[10] = ((r[9] as u32) >> 30) as u64;
                r[10] = ((r[10] as u32).wrapping_add(1u32)) as u64;
                r[11] = (51386u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (57350u32 << 16)) as u64;
                r[12] = (45510u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (27399u32 << 16)) as u64;
                r[13] = (20115u32) as u64;
                r[14] = (21072u32) as u64;
                block = 0x102f3c62c;
            }
            0x102f3c62c => {
                r[17] = ((r[17] as u32) ^ (r[9] as u32)) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[11] as u32))) as u64;
                r[0] = ((r[17] as u32).rotate_right(1)) as u64;
                r[1] = ((r[16] as u32).rotate_right(12)) as u64;
                r[0] = ((r[1] as u32).wrapping_add((r[0] as u32))) as u64;
                r[15] = ((r[0] as u32) ^ (r[15] as u32)) as u64;
                r[17] = ((r[16] as u32) ^ (r[17] as u32)) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[0] = ((r[17] as u32).rotate_right(27)) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[0] = ((r[16] as u32).rotate_right(6)) as u64;
                r[1] = ((r[15] as u32).rotate_right(11)) as u64;
                r[0] = ((r[0] as u32).wrapping_add((r[1] as u32))) as u64;
                r[17] = ((r[0] as u32) ^ (r[17] as u32)) as u64;
                r[16] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                r[15] = ((r[15] as u32) ^ (r[17] as u32).rotate_right(15)) as u64;
                r[0] = ((r[15] as u32) & 255u32) as u64;
                r[0] = ((r[0] as u32).wrapping_add(121u32)) as u64;
                r[0] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[0] as u32) as u64) as usize]) as u64;
                r[0] = ((r[16] as u32) ^ (r[0] as u32)) as u64;
                r[17] = ((r[0] as u32).wrapping_add((r[17] as u32))) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[15] as u32))) as u64;
                r[16] = ((r[17] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[15] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                r[17] = ((r[15] as u32).wrapping_add((r[0] as u32))) as u64;
                r[15] = ((r[16] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[12] as u32))) as u64;
                r[0] = ((r[17] as u32) ^ (r[16] as u32)) as u64;
                r[16] = ((r[15] as u32).rotate_right(17)) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[13] as u32))) as u64;
                r[1] = ((r[0] as u32).wrapping_add((r[14] as u32))) as u64;
                r[17] = ((r[1] as u32) ^ (r[17] as u32)) as u64;
                r[16] = ((r[17] as u32) ^ (r[16] as u32)) as u64;
                r[15] = ((r[0] as u32).wrapping_add((r[15] as u32))) as u64;
                r[17] = ((r[0] as u32) ^ (r[16] as u32).rotate_right(5)) as u64;
                carry = (r[10] as u32) >= 1u32;
                r[10] = ((r[10] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[10] as u32) == 0;
                block = if !zero { 0x102f3c62c } else { 0x102f3c6c4 };
                continue;
            }
            0x102f3c6c4 => {
                r[8] = ((r[16] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[17] as u32) ^ (r[15] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3c6d0 => {
                r[8] = ((r[2] as u32) & 255u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(15u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[9] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[1] as u32))) as u64;
                r[10] = ((r[3] as u32).rotate_right(24)) as u64;
                r[10] = ((r[2] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[4] as u32).wrapping_add((r[3] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[10] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(219u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[13] = ((r[9] as u32) ^ (r[4] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = (1134u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (36151u32 << 16)) as u64;
                r[14] = ((r[13] as u32).rotate_right(29)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(325u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[14] = ((r[11] as u32).rotate_right(1)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[15] = (53921u32) as u64;
                r[15] = (((r[15] as u32) & 65535u32) | (7330u32 << 16)) as u64;
                r[13] = ((r[13] as u32).wrapping_mul((r[15] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = (36758u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (55212u32 << 16)) as u64;
                r[10] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[9] as u32).rotate_right(10)) as u64;
                r[14] = (9083u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (8651u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[15] = ((r[9] as u32).rotate_right(13)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[10] = ((r[10] as u32).rotate_right(12)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[12] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(233u32)) as u64;
                r[11] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = (62658u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (49217u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294967288u32) as u64;
                r[13] = ((r[13] as u32) | !((r[9] as u32) >> 18)) as u64;
                r[14] = (33167u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (62290u32 << 16)) as u64;
                r[15] = (20045u32) as u64;
                r[15] = (((r[15] as u32) & 65535u32) | (40883u32 << 16)) as u64;
                block = 0x102f3c7f0;
            }
            0x102f3c7f0 => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[16] = ((r[11] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(28u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[10] = ((r[16] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[12] as u32)
                    .wrapping_mul((r[14] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[16] = ((r[11] as u32).wrapping_mul((r[15] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[16] as u32)) as u64;
                r[16] = ((r[12] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(119u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[16] = ((r[10] as u32).rotate_right(26)) as u64;
                r[12] = ((r[16] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32).rotate_right(8)) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[16] = ((r[11] as u32).rotate_right(31)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[16] = ((r[12] as u32).rotate_right(29)) as u64;
                r[16] = ((r[16] as u32).wrapping_add(114u32)) as u64;
                r[17] = ((r[10] as u32).wrapping_sub(3234u32)) as u64;
                r[16] = ((r[17] as u32) ^ (r[16] as u32)) as u64;
                r[11] = ((r[16] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                carry = (r[13] as u32).overflowing_add(1u32).1;
                r[13] = ((r[13] as u32).wrapping_add(1u32)) as u64;
                zero = (r[13] as u32) == 0;
                block = if !carry { 0x102f3c7f0 } else { 0x102f3c864 };
                continue;
            }
            0x102f3c864 => {
                r[13] = (4294967288u32) as u64;
                r[13] = ((r[13] as u32) | !((r[10] as u32) >> 11)) as u64;
                r[14] = (29895u32) as u64;
                block = 0x102f3c870;
            }
            0x102f3c870 => {
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[15] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[16] = ((r[12] as u32).rotate_right(11)) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[14] as u32))) as u64;
                r[17] = ((r[15] as u32).wrapping_sub(660u32)) as u64;
                r[16] = ((r[17] as u32) ^ (r[16] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[9] = ((r[16] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[16] as u32))) as u64;
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[15] = ((r[11] as u32).rotate_right(14)) as u64;
                r[16] = ((r[12] as u32).rotate_right(7)) as u64;
                r[15] = ((r[16] as u32).wrapping_add((r[15] as u32))) as u64;
                r[9] = ((r[15] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                carry = (r[13] as u32).overflowing_add(1u32).1;
                r[13] = ((r[13] as u32).wrapping_add(1u32)) as u64;
                zero = (r[13] as u32) == 0;
                block = if !carry { 0x102f3c870 } else { 0x102f3c8bc };
                continue;
            }
            0x102f3c8bc => {
                block = if ((r[9] as u32) & (1 << 11)) == 0 {
                    0x102f40c00
                } else {
                    0x102f3c8c0
                };
                continue;
            }
            0x102f3c8c0 => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(28)) as u64;
                r[14] = ((r[12] as u32).rotate_right(3)) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(28)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(474u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = (42543u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (34853u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(439u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[14] = ((r[10] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(53u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[12] = ((r[14] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[14] = ((r[12] as u32).rotate_right(6)) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[10] as u32).rotate_right(9)) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[13] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(21)) as u64;
                r[14] = (21746u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (12666u32) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(12)) as u64;
                r[14] = (7017u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294954409u32) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32).rotate_right(20)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(90u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                block = 0x102f40c00;
                continue;
            }
            0x102f3c99c => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[1] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = ((r[3] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = (15220u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (36744u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[11] = ((r[10] as u32).rotate_right(15)) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                zero = ((r[2] as u32) & 134217728u32) == 0;
                r[9] = (if zero { (r[1] as u32) } else { (r[9] as u32) }) as u64;
                r[10] = (if zero { (r[3] as u32) } else { (r[10] as u32) }) as u64;
                r[8] = (if zero { (r[4] as u32) } else { (r[8] as u32) }) as u64;
                r[11] = (37312u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (52282u32 << 16)) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(9)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub(259u32)) as u64;
                r[13] = (4294948790u32) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).rotate_right(29)) as u64;
                r[13] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[14] = (17936u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (6722u32) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[14] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[13] as u32).rotate_right(30)) as u64;
                r[12] = ((r[8] as u32).rotate_right(12)) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(17)) as u64;
                r[11] = ((r[13] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = (29527u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (62819u32 << 16)) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[8] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[8] = ((r[10] as u32) & 255u32) as u64;
                r[14] = ((r[8] as u32).wrapping_add(74u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[13] as u32).rotate_right(3)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(25)) as u64;
                r[14] = ((r[12] as u32).rotate_right(30)) as u64;
                r[9] = ((r[14] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (25395u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (2816u32 << 16)) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(348u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                block = if ((r[9] as u32) & (1 << 29)) == 0 {
                    0x102f3cb14
                } else {
                    0x102f3cae0
                };
                continue;
            }
            0x102f3cae0 => {
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(21)) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(30)) as u64;
                r[11] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_neg()) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                block = 0x102f3cb14;
            }
            0x102f3cb14 => {
                r[13] = ((r[10] as u32).rotate_right(6)) as u64;
                r[14] = ((r[11] as u32).rotate_right(13)) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = ((r[11] as u32).rotate_right(27)) as u64;
                r[15] = ((r[12] as u32).rotate_right(5)) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[13] = (19571u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (42383u32 << 16)) as u64;
                r[11] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = (5573u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (20159u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(316u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(301u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(325u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (45466u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (60206u32 << 16)) as u64;
                r[13] = ((r[9] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(26)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(27)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(6)) as u64;
                r[14] = (23621u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[11] as u32).wrapping_add(434u32)) as u64;
                r[9] = ((r[14] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(31)) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(19)) as u64;
                r[14] = ((r[11] as u32).rotate_right(4)) as u64;
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(402u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f3cc10;
            }
            0x102f3cc10 => {
                r[8] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3cc18 => {
                block = if ((r[2] as u32) & (1 << 14)) == 0 {
                    0x102f3cc6c
                } else {
                    0x102f3cc1c
                };
                continue;
            }
            0x102f3cc1c => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[3] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(108u32)) as u64;
                r[10] = (4360458240u64) as u64;
                r[10] = ((r[10]).wrapping_add(1256u64)) as u64;
                r[9] =
                    (TABLE[((r[10] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[1] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[3] as u32)) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[12] = (45213u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (16471u32 << 16)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[1] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(199u32)) as u64;
                r[9] =
                    (TABLE[((r[10] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[3] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[4] = ((r[8] as u32).wrapping_sub((r[1] as u32))) as u64;
                block = 0x102f3cc6c;
            }
            0x102f3cc6c => {
                block = if ((r[1] as u32) & (1 << 7)) == 0 {
                    0x102f3ccf4
                } else {
                    0x102f3cc70
                };
                continue;
            }
            0x102f3cc70 => {
                r[8] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[9] = ((r[2] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = (28920u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (26043u32 << 16)) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[3] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[8] as u32).rotate_right(17)) as u64;
                r[12] = (4294947616u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (4294958822u32) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[11] = ((r[10] as u32).rotate_right(29)) as u64;
                r[12] = ((r[8] as u32).rotate_right(30)) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[9] as u32).rotate_right(29)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[2] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[11] = (4360458240u64) as u64;
                r[11] = ((r[11]).wrapping_add(1256u64)) as u64;
                r[9] = ((r[9] as u32).wrapping_add(43u32)) as u64;
                r[9] =
                    (TABLE[((r[11] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[3] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[2] as u32))) as u64;
                r[4] = ((r[8] as u32).wrapping_add((r[3] as u32))) as u64;
                block = 0x102f3ccf4;
            }
            0x102f3ccf4 => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[3] as u32).rotate_right(2)) as u64;
                r[10] = ((r[8] as u32).rotate_right(25)) as u64;
                r[9] = ((r[1] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[8] as u32) ^ (r[3] as u32)) as u64;
                r[11] = ((r[9] as u32).rotate_right(11)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(26)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                zero = ((r[2] as u32) & 65536u32) == 0;
                r[9] = (if zero { (r[1] as u32) } else { (r[9] as u32) }) as u64;
                r[10] = (if zero { (r[3] as u32) } else { (r[10] as u32) }) as u64;
                r[11] = (if zero { (r[4] as u32) } else { (r[8] as u32) }) as u64;
                r[8] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[8] as u32).wrapping_add(322u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = (8599u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (64855u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(449u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[14] = ((r[9] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(14u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(141u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[9] as u32).rotate_right(20)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(20)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(7)) as u64;
                r[14] = ((r[9] as u32).rotate_right(22)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[15] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[10] = (24731u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (21512u32 << 16)) as u64;
                r[16] = ((r[14] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[10] = (4294967288u32) as u64;
                r[10] = ((r[10] as u32) | !((r[9] as u32) >> 8)) as u64;
                r[11] = (49564u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (22110u32 << 16)) as u64;
                r[12] = (31128u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (1743u32 << 16)) as u64;
                r[13] = (15388u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (41324u32 << 16)) as u64;
                block = 0x102f3ce0c;
            }
            0x102f3ce0c => {
                r[16] = ((r[16] as u32) ^ (r[9] as u32)) as u64;
                r[17] = ((r[15] as u32).rotate_right(2)) as u64;
                r[14] = ((r[17] as u32).wrapping_add((r[14] as u32))) as u64;
                r[17] = ((r[16] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(105u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[15] = ((r[17] as u32).wrapping_add((r[15] as u32))) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[17] = ((r[15] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(328u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[17] = ((r[16] as u32).wrapping_mul((r[11] as u32))) as u64;
                r[15] = ((r[17] as u32) ^ (r[15] as u32)) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[17] = ((r[15] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(19u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[17] as u32))) as u64;
                r[15] = ((r[16] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[15] as u32))) as u64;
                r[17] = ((r[14] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(146u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[17] as u32))) as u64;
                r[17] = ((r[15] as u32).rotate_right(25)) as u64;
                r[0] = ((r[16] as u32).rotate_right(27)) as u64;
                r[14] = ((r[0] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[17] as u32))) as u64;
                r[17] = ((r[15] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[0] = ((r[14] as u32) & 255u32) as u64;
                r[0] = ((r[0] as u32).wrapping_add(28u32)) as u64;
                r[0] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[0] as u32) as u64) as usize]) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[14] = ((r[14] as u32) ^ (r[17] as u32).rotate_right(16)) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[16] = ((r[14] as u32).wrapping_add((r[16] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[17] = ((r[16] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(411u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[17] as u32))) as u64;
                r[17] = ((r[14] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[16] = ((r[17] as u32) ^ (r[16] as u32)) as u64;
                carry = (r[10] as u32).overflowing_add(1u32).1;
                r[10] = ((r[10] as u32).wrapping_add(1u32)) as u64;
                zero = (r[10] as u32) == 0;
                block = if !carry { 0x102f3ce0c } else { 0x102f3cec0 };
                continue;
            }
            0x102f3cec0 => {
                r[8] = ((r[14] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f3d118;
                continue;
            }
            0x102f3cec8 => {
                r[9] = ((r[1] as u32).wrapping_sub((r[2] as u32))) as u64;
                r[10] = ((r[3] as u32) & 255u32) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[10] = ((r[10] as u32).wrapping_add(461u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[2] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = (47138u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (21103u32 << 16)) as u64;
                r[11] = ((r[4] as u32).wrapping_mul((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[3] as u32)) as u64;
                r[12] = ((r[4] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = (34814u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (58741u32 << 16)) as u64;
                r[10] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(40u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(4)) as u64;
                r[14] = ((r[9] as u32).rotate_right(19)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(12)) as u64;
                r[14] = (4926u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (15151u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32).rotate_right(27)) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(400u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(8)) as u64;
                r[14] = (4294962421u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[11] as u32).wrapping_sub(2647u32)) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[14] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[15] = ((r[11] as u32).rotate_right(28)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[14] = ((r[14] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(432u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (1158u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (58374u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = (21392u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (26222u32 << 16)) as u64;
                r[11] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = (13649u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (46517u32 << 16)) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = ((r[10] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(76u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[11] as u32).rotate_right(18)) as u64;
                r[15] = (31247u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = (34095u32) as u64;
                r[15] = (((r[15] as u32) & 65535u32) | (46517u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[15] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[13] as u32).rotate_right(18)) as u64;
                r[14] = ((r[9] as u32).rotate_right(10)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(12)) as u64;
                r[13] = ((r[13] as u32).wrapping_add(3610u32)) as u64;
                r[14] = (22192u32) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[9] = ((r[14] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(10)) as u64;
                r[14] = ((r[12] as u32).rotate_right(28)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[9] as u32).rotate_right(21)) as u64;
                r[14] = (4294949247u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294950416u32) as u64;
                r[14] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[14] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(396u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[15] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[16] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[11] = (((r[9] as u32) >> 27) & 7u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(1u32)) as u64;
                r[12] = (22897u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (45372u32 << 16)) as u64;
                r[13] = (10805u32) as u64;
                r[14] = (5498u32) as u64;
                block = 0x102f3d0bc;
            }
            0x102f3d0bc => {
                r[16] = ((r[16] as u32) ^ (r[9] as u32)) as u64;
                r[17] = ((r[15] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(143u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[10] = ((r[17] as u32).wrapping_add((r[10] as u32))) as u64;
                r[15] = ((r[16] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[10] as u32))) as u64;
                r[17] = ((r[16] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[0] = ((r[15] as u32).rotate_right(28)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[15] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                r[16] = ((r[10] as u32) ^ (r[17] as u32)) as u64;
                r[10] = ((r[15] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[17] = ((r[10] as u32).rotate_right(28)) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[13] as u32))) as u64;
                r[0] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[17] = ((r[17] as u32) ^ (r[0] as u32)) as u64;
                r[16] = ((r[17] as u32).wrapping_add((r[16] as u32))) as u64;
                carry = (r[11] as u32) >= 1u32;
                r[11] = ((r[11] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[11] as u32) == 0;
                block = if !zero { 0x102f3d0bc } else { 0x102f3d114 };
                continue;
            }
            0x102f3d114 => {
                r[8] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f3d118;
            }
            0x102f3d118 => {
                r[9] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3d120 => {
                block = if ((r[2] as u32) & (1 << 31)) == 0 {
                    0x102f3d194
                } else {
                    0x102f3d124
                };
                continue;
            }
            0x102f3d124 => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[1] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = ((r[8] as u32) ^ (r[3] as u32)) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(247u32)) as u64;
                r[12] = (4360458240u64) as u64;
                r[12] = ((r[12]).wrapping_add(1256u64)) as u64;
                r[11] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[8] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(131u32)) as u64;
                r[11] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[9] as u32).rotate_right(27)) as u64;
                r[12] = ((r[10] as u32).rotate_right(4)) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[10] as u32).rotate_right(10)) as u64;
                r[12] = ((r[8] as u32).rotate_right(13)) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[1] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[3] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[4] = ((r[8] as u32) ^ (r[1] as u32).rotate_right(21)) as u64;
                block = 0x102f3d194;
            }
            0x102f3d194 => {
                r[8] = (((r[1] as u32) >> 25) & 7u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[10] = (12753u32) as u64;
                r[11] = (10675u32) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[12] = (10334u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (29808u32 << 16)) as u64;
                r[13] = (51385u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (5949u32 << 16)) as u64;
                block = 0x102f3d1bc;
            }
            0x102f3d1bc => {
                r[14] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[15] = ((r[14] as u32).wrapping_add((r[3] as u32))) as u64;
                r[16] = ((r[15] as u32) ^ (r[2] as u32)) as u64;
                r[17] = ((r[15] as u32).rotate_right(31)) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[17] = ((r[15] as u32).rotate_right(1)) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[10] as u32))) as u64;
                r[0] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[17] = ((r[0] as u32) ^ (r[17] as u32)) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[17] = ((r[16] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(221u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[15] = ((r[14] as u32) ^ (r[15] as u32)) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[17] = ((r[14] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(186u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = ((r[15] as u32) ^ (r[17] as u32)) as u64;
                r[17] = ((r[16] as u32).wrapping_add((r[15] as u32))) as u64;
                r[14] = ((r[17] as u32) ^ (r[14] as u32)) as u64;
                r[17] = ((r[15] as u32).wrapping_add((r[12] as u32))) as u64;
                r[16] = ((r[16] as u32) ^ (r[17] as u32)) as u64;
                r[17] = ((r[14] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(136u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[17] = ((r[16] as u32).wrapping_add((r[15] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[17] = ((r[15] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(100u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[4] = ((r[16] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[16] = ((r[14] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[15] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                r[14] = ((r[14] as u32) ^ (r[4] as u32)) as u64;
                r[2] = ((r[4] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[3] = ((r[15] as u32).wrapping_sub((r[14] as u32))) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f3d1bc } else { 0x102f3d264 };
                continue;
            }
            0x102f3d264 => {
                block = if ((r[2] as u32) & (1 << 4)) == 0 {
                    0x102f3d2b0
                } else {
                    0x102f3d268
                };
                continue;
            }
            0x102f3d268 => {
                r[9] = ((r[2] as u32) ^ (r[4] as u32)) as u64;
                r[10] = ((r[3] as u32) ^ (r[1] as u32)) as u64;
                r[11] = ((r[9] as u32).rotate_right(20)) as u64;
                r[12] = ((r[10] as u32).rotate_right(6)) as u64;
                r[12] = ((r[3] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(9)) as u64;
                r[13] = ((r[11] as u32).rotate_right(31)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(406u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[1] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[10] = (9197u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (63234u32 << 16)) as u64;
                r[3] = ((r[9] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[4] = ((r[9] as u32).wrapping_sub((r[1] as u32))) as u64;
                block = 0x102f3d2b0;
            }
            0x102f3d2b0 => {
                r[9] = ((r[1] as u32) ^ (r[2] as u32)) as u64;
                r[10] = ((r[3] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(497u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[1] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[4] as u32) ^ (r[3] as u32)) as u64;
                r[12] = ((r[4] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = (65072u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (37277u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(5)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(16)) as u64;
                r[14] = ((r[12] as u32).rotate_right(9)) as u64;
                r[10] = ((r[14] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(14)) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(25)) as u64;
                r[14] = ((r[11] as u32).rotate_right(25)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = (4294950720u32) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = (5784u32) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(56u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(35u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = (11939u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (64122u32 << 16)) as u64;
                r[10] = ((r[12] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                block = 0x102f3f310;
                continue;
            }
            0x102f3d38c => {
                r[9] = ((r[2] as u32) & 255u32) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[9] = ((r[9] as u32).wrapping_add(271u32)) as u64;
                r[9] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[1] as u32)) as u64;
                r[10] = ((r[3] as u32).rotate_right(17)) as u64;
                r[11] = ((r[4] as u32).rotate_right(18)) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[2] as u32)) as u64;
                r[11] = ((r[4] as u32).wrapping_add((r[3] as u32))) as u64;
                r[12] = ((r[4] as u32) ^ (r[9] as u32).rotate_right(26)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32).rotate_right(8)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = (40163u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (21579u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32).rotate_right(15)) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = (30267u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (11382u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32).rotate_right(30)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = (3116u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (17348u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[16] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                block = if ((r[10] as u32) & (1 << 23)) == 0 {
                    0x102f3d4a0
                } else {
                    0x102f3d414
                };
                continue;
            }
            0x102f3d414 => {
                r[12] = ((r[16] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(20)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32).rotate_right(12)) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(448u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = (50445u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (35139u32 << 16)) as u64;
                r[11] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(3)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(23)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = (58908u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (6275u32 << 16)) as u64;
                r[12] = ((r[11] as u32)
                    .wrapping_mul((r[9] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[13] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(315u32)) as u64;
                r[9] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(22u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[16] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                block = 0x102f3d4a0;
            }
            0x102f3d4a0 => {
                r[12] = (((r[9] as u32) >> 4) & 7u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(1u32)) as u64;
                r[13] = (49178u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (16114u32 << 16)) as u64;
                r[14] = (21204u32) as u64;
                r[15] = (4294945402u32) as u64;
                block = 0x102f3d4b8;
            }
            0x102f3d4b8 => {
                r[16] = ((r[16] as u32) ^ (r[9] as u32)) as u64;
                r[17] = ((r[16] as u32).rotate_right(8)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[17] as u32).wrapping_add((r[11] as u32))) as u64;
                r[17] = ((r[10] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(26u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[16] = ((r[17] as u32) ^ (r[16] as u32)) as u64;
                r[17] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[17] as u32))) as u64;
                r[11] = ((r[16] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[16] as u32) ^ (r[10] as u32)) as u64;
                r[17] = ((r[10] as u32).wrapping_add((r[16] as u32))) as u64;
                r[11] = ((r[17] as u32).wrapping_add((r[11] as u32))) as u64;
                r[17] = ((r[10] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[16] = ((r[17] as u32) ^ (r[16] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[16] = ((r[10] as u32) ^ (r[16] as u32)) as u64;
                r[17] = ((r[11] as u32).rotate_right(7)) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[14] as u32))) as u64;
                r[0] = ((r[16] as u32).wrapping_add((r[15] as u32))) as u64;
                r[17] = ((r[17] as u32) ^ (r[0] as u32)) as u64;
                r[10] = ((r[17] as u32).wrapping_add((r[10] as u32))) as u64;
                r[17] = ((r[16] as u32).rotate_right(28)) as u64;
                r[0] = ((r[10] as u32).rotate_right(1)) as u64;
                r[11] = ((r[17] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[0] as u32))) as u64;
                r[17] = ((r[10] as u32).rotate_right(18)) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[17] as u32))) as u64;
                carry = (r[12] as u32) >= 1u32;
                r[12] = ((r[12] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[12] as u32) == 0;
                block = if !zero { 0x102f3d4b8 } else { 0x102f3d540 };
                continue;
            }
            0x102f3d540 => {
                block = 0x102f3e808;
                continue;
            }
            0x102f3d544 => {
                r[8] = ((r[1] as u32).wrapping_sub((r[2] as u32))) as u64;
                r[9] = ((r[3] as u32).rotate_right(27)) as u64;
                r[10] = (5889u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = (23495u32) as u64;
                r[10] = ((r[4] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[2] as u32))) as u64;
                r[10] = ((r[4] as u32).rotate_right(25)) as u64;
                r[11] = ((r[8] as u32).rotate_right(21)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[3] as u32)) as u64;
                r[11] = ((r[9] as u32).rotate_right(7)) as u64;
                r[12] = ((r[10] as u32).rotate_right(30)) as u64;
                r[13] = ((r[8] as u32).wrapping_add((r[4] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[11] = ((r[10] as u32).rotate_right(15)) as u64;
                r[12] = (24084u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (4294950482u32) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[13] as u32).rotate_right(13)) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[8] as u32).rotate_right(2)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = (44353u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (11975u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[8] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[8] as u32).wrapping_add(327u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(269u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (60260u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (56645u32 << 16)) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[13] = (24215u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (43572u32 << 16)) as u64;
                r[12] = ((r[9] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = (37956u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (31744u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(28)) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32).rotate_right(7)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = (39903u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (61689u32 << 16)) as u64;
                r[14] = ((r[10] as u32).rotate_right(10)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[14] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = (52065u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (57650u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(233u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[13] = (33192u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (50397u32 << 16)) as u64;
                r[11] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = (60342u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (44431u32 << 16)) as u64;
                r[9] = ((r[10] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[14] = ((r[10] as u32).rotate_right(14)) as u64;
                r[14] = ((r[9] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32).rotate_right(2)) as u64;
                r[15] = (4294938990u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = (4294941544u32) as u64;
                r[15] = ((r[12] as u32).wrapping_add((r[15] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[15] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[12] as u32) ^ (r[14] as u32).rotate_right(15)) as u64;
                r[12] = (58999u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (20087u32 << 16)) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[14] as u32)) as u64;
                r[13] = ((r[9] as u32).rotate_right(20)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(375u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[14] = ((r[12] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(36u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = (56197u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (52117u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[9] as u32).rotate_right(16)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(4)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = (64474u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (38898u32 << 16)) as u64;
                r[11] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(238u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(122u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[12] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[8] as u32).rotate_right(18)) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(13)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(8)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32).rotate_right(16)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3d7b8 => {
                r[8] = ((r[2] as u32).wrapping_add((r[1] as u32))) as u64;
                r[9] = ((r[3] as u32).rotate_right(23)) as u64;
                r[10] = ((r[4] as u32).rotate_right(3)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[2] as u32))) as u64;
                r[11] = (6781u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (11821u32) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[3] as u32))) as u64;
                r[11] = ((r[8] as u32).rotate_right(24)) as u64;
                r[12] = ((r[9] as u32).rotate_right(24)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[4] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[12] = (8810u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (57238u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[8] = (62023u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (29340u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[8] as u32).wrapping_add(112u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = (37978u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (57057u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = (2414u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (11471u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(428u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(16)) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32).rotate_right(1)) as u64;
                r[14] = ((r[10] as u32).rotate_right(19)) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(4)) as u64;
                r[14] = (4294946023u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[9] as u32).wrapping_sub(669u32)) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[14] as u32)) as u64;
                r[15] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(8)) as u64;
                r[13] = (4294951975u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (7087u32) as u64;
                r[13] = ((r[15] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[16] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[17] = ((r[10] as u32).wrapping_add((r[15] as u32))) as u64;
                r[10] = (4294967288u32) as u64;
                r[10] = ((r[10] as u32) | !((r[9] as u32) >> 2)) as u64;
                r[11] = (1059u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (9847u32 << 16)) as u64;
                r[12] = (4294945731u32) as u64;
                r[13] = (6372u32) as u64;
                r[14] = (42203u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (16590u32 << 16)) as u64;
                block = 0x102f3d90c;
            }
            0x102f3d90c => {
                r[17] = ((r[17] as u32) ^ (r[9] as u32)) as u64;
                r[0] = ((r[16] as u32).rotate_right(6)) as u64;
                r[15] = ((r[0] as u32).wrapping_add((r[15] as u32))) as u64;
                r[16] = ((r[17] as u32).wrapping_add((r[16] as u32))) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[15] as u32))) as u64;
                r[17] = ((r[17] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[11] as u32))) as u64;
                r[15] = ((r[16] as u32).wrapping_add((r[15] as u32))) as u64;
                r[0] = ((r[17] as u32) & 255u32) as u64;
                r[0] = ((r[0] as u32).wrapping_add(299u32)) as u64;
                r[0] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[0] as u32) as u64) as usize]) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[0] = ((r[15] as u32).rotate_right(21)) as u64;
                r[1] = ((r[16] as u32).rotate_right(18)) as u64;
                r[0] = ((r[1] as u32).wrapping_add((r[0] as u32))) as u64;
                r[17] = ((r[0] as u32) ^ (r[17] as u32)) as u64;
                r[0] = ((r[16] as u32).rotate_right(4)) as u64;
                r[0] = ((r[0] as u32).wrapping_add((r[12] as u32))) as u64;
                r[1] = ((r[17] as u32).wrapping_add((r[13] as u32))) as u64;
                r[15] = ((r[0] as u32) ^ (r[15] as u32)) as u64;
                r[15] = ((r[15] as u32) ^ (r[1] as u32)) as u64;
                r[16] = ((r[17] as u32).wrapping_add((r[16] as u32))) as u64;
                r[0] = ((r[15] as u32).wrapping_add((r[17] as u32))) as u64;
                r[15] = ((r[15] as u32) ^ (r[16] as u32)) as u64;
                r[1] = ((r[0] as u32) ^ (r[16] as u32)) as u64;
                r[16] = ((r[0] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[17] = ((r[16] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[1] as u32))) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[2] = ((r[15] as u32) & 255u32) as u64;
                r[2] = ((r[2] as u32).wrapping_add(475u32)) as u64;
                r[2] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[2] as u32) as u64) as usize]) as u64;
                r[17] = ((r[17] as u32) ^ (r[2] as u32)) as u64;
                carry = (r[10] as u32).overflowing_add(1u32).1;
                r[10] = ((r[10] as u32).wrapping_add(1u32)) as u64;
                zero = (r[10] as u32) == 0;
                block = if !carry { 0x102f3d90c } else { 0x102f3d998 };
                continue;
            }
            0x102f3d998 => {
                r[9] = ((r[9] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[10] = (23333u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (48945u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[15] as u32) ^ (r[16] as u32)) as u64;
                r[11] = ((r[9] as u32).rotate_right(7)) as u64;
                r[12] = ((r[16] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[17] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(21)) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(271u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = (37732u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (40086u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(28)) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32).rotate_right(7)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = (14482u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (42366u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(223u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(31)) as u64;
                r[14] = ((r[11] as u32).rotate_right(11)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(54u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[11] = (2304u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (59271u32 << 16)) as u64;
                r[9] = ((r[10] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = (60566u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (36089u32 << 16)) as u64;
                r[13] = ((r[9] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = (55350u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (5592u32 << 16)) as u64;
                r[10] = ((r[9] as u32).wrapping_mul((r[10] as u32))) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32).rotate_right(31)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3da88 => {
                r[8] = ((r[2] as u32) & 255u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(117u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[9] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[1] as u32))) as u64;
                r[10] = ((r[4] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(243u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[11] = ((r[2] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[3] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(10)) as u64;
                r[13] = ((r[11] as u32).rotate_right(3)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[4] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(31)) as u64;
                r[14] = (4294958277u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[10] as u32).wrapping_add(2334u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(46u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[14] as u32)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(173u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[14] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[15] = (36474u32) as u64;
                r[15] = (((r[15] as u32) & 65535u32) | (7563u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[15] as u32))) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = (17159u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (50748u32 << 16)) as u64;
                r[13] = ((r[9] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(122u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = (57551u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (53741u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(228u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(26)) as u64;
                r[14] = (30944u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4247u32) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(24)) as u64;
                r[14] = ((r[9] as u32).rotate_right(22)) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(6)) as u64;
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[14] = ((r[10] as u32).rotate_right(31)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[13] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[14] = ((r[12] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(335u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[15] = ((r[9] as u32).rotate_right(29)) as u64;
                r[10] = ((r[10] as u32) ^ (r[14] as u32)) as u64;
                r[16] = ((r[13] as u32).rotate_right(21)) as u64;
                r[15] = ((r[15] as u32).wrapping_add((r[16] as u32))) as u64;
                r[12] = ((r[15] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[14] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = (61044u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (50308u32 << 16)) as u64;
                r[9] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(31)) as u64;
                r[13] = ((r[13] as u32).wrapping_add(3041u32)) as u64;
                r[14] = (29997u32) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[14] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[9] as u32).rotate_right(20)) as u64;
                r[14] = ((r[11] as u32).rotate_right(20)) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(12)) as u64;
                r[14] = ((r[12] as u32).rotate_right(29)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[14] = ((r[11] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(478u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[14] = ((r[9] as u32) ^ (r[14] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = (44128u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (21222u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[14] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[12] as u32) ^ (r[13] as u32).rotate_right(25)) as u64;
                r[12] = ((r[10] as u32).rotate_right(13)) as u64;
                r[14] = (4294945850u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294962605u32) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(17)) as u64;
                r[14] = ((r[10] as u32).rotate_right(24)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(20)) as u64;
                r[14] = ((r[12] as u32).rotate_right(25)) as u64;
                r[10] = ((r[10] as u32) ^ (r[9] as u32).rotate_right(25)) as u64;
                r[9] = ((r[14] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(485u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = (39996u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (26755u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32).rotate_right(15)) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(316u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[9] as u32) ^ (r[11] as u32).rotate_right(29)) as u64;
                r[9] = ((r[12] as u32).rotate_right(19)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = (50025u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (62639u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[8] as u32).rotate_right(16)) as u64;
                r[13] = ((r[9] as u32).rotate_right(23)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3dd38 => {
                r[8] = ((r[2] as u32).rotate_right(21)) as u64;
                r[9] = ((r[1] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = ((r[3] as u32) & 255u32) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[10] = ((r[10] as u32).wrapping_add(470u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[2] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = (24109u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (31276u32 << 16)) as u64;
                r[11] = ((r[4] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[3] as u32)) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[4] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(10)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(17)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[9] as u32).rotate_right(22)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(475u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (18384u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (35060u32 << 16)) as u64;
                r[11] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(6)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(12)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(17)) as u64;
                r[14] = (4294948532u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (10074u32) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[9] = ((r[14] as u32) ^ (r[9] as u32)) as u64;
                r[14] = ((r[11] as u32).rotate_right(5)) as u64;
                r[15] = ((r[12] as u32).rotate_right(1)) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(135u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = (24780u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (15291u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = (52750u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (20424u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(28)) as u64;
                r[14] = ((r[10] as u32).rotate_right(20)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(8)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(19)) as u64;
                r[14] = ((r[12] as u32).rotate_right(29)) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(450u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(31)) as u64;
                r[14] = ((r[12] as u32).rotate_right(11)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[13] = (19645u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (6082u32 << 16)) as u64;
                r[10] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(364u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (31807u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (2043u32 << 16)) as u64;
                r[14] = ((r[10] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(309u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[12] = ((r[9] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[14] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(191u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[12] as u32).rotate_right(23)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(16)) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(25)) as u64;
                r[13] = ((r[8] as u32).rotate_right(27)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(7)) as u64;
                r[13] = ((r[10] as u32).rotate_right(4)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = (44753u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (27343u32 << 16)) as u64;
                r[12] = ((r[11] as u32).wrapping_mul((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = (35939u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (62046u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = (63089u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (56080u32 << 16)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(5)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[8] as u32).rotate_right(26)) as u64;
                r[13] = (4294955228u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (8473u32) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                block = 0x102f40500;
                continue;
            }
            0x102f3dfb0 => {
                r[8] = ((r[2] as u32).wrapping_add((r[1] as u32))) as u64;
                r[9] = (23607u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (18207u32 << 16)) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[3] as u32) & 255u32) as u64;
                r[10] = ((r[8] as u32).wrapping_add(188u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[2] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = (35601u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (53923u32 << 16)) as u64;
                r[11] = ((r[4] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[3] as u32)) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(315u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[12] = ((r[4] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = (8451u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (59889u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(4)) as u64;
                r[14] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[15] = ((r[9] as u32).rotate_right(4)) as u64;
                r[16] = ((r[14] as u32).rotate_right(11)) as u64;
                r[12] = ((r[16] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[15] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[13] = (64572u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (40998u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[13] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(54u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(21)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(159u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(145u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = (24856u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (21515u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(23u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(3)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(14)) as u64;
                r[14] = ((r[10] as u32).rotate_right(31)) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(7)) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(8)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(424u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(12)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(23)) as u64;
                r[14] = ((r[10] as u32).rotate_right(30)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(27)) as u64;
                r[14] = ((r[11] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(456u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[13] = (34434u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (12552u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[13] = (59591u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (48752u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(241u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[11] = ((r[12] as u32) ^ (r[9] as u32).rotate_right(23)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = (39952u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (59562u32 << 16)) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = (12802u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (65528u32 << 16)) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[8] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[13] as u32).rotate_right(19)) as u64;
                r[9] = ((r[9] as u32).rotate_right(8)) as u64;
                r[12] = (4294958865u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[8] as u32).wrapping_sub(491u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[10] as u32).rotate_right(20)) as u64;
                r[13] = ((r[9] as u32).rotate_right(26)) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(8)) as u64;
                r[13] = (5121u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294946015u32) as u64;
                r[13] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[10] as u32).rotate_right(11)) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = (46168u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (16233u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                block = 0x102f3f098;
                continue;
            }
            0x102f3e250 => {
                r[9] = ((r[1] as u32).wrapping_sub((r[2] as u32))) as u64;
                r[8] = ((r[3] as u32) & 255u32) as u64;
                r[10] = ((r[8] as u32).wrapping_add(51u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[2] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[4] as u32))) as u64;
                r[12] = ((r[3] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(5)) as u64;
                r[14] = (25954u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4835u32) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (19261u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (33085u32 << 16)) as u64;
                r[13] = ((r[12] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[9] as u32).rotate_right(14)) as u64;
                r[14] = (4296u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (31300u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(31)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(31)) as u64;
                r[14] = ((r[9] as u32).rotate_right(17)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[12] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(169u32)) as u64;
                r[11] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32).rotate_right(26)) as u64;
                r[14] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = (7977u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (61389u32 << 16)) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[9] = ((r[11] as u32).rotate_right(26)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[12] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(497u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[13] = (49028u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (37530u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                block = if ((r[9] as u32) & (1 << 10)) != 0 {
                    0x102f40a84
                } else {
                    0x102f3e338
                };
                continue;
            }
            0x102f3e338 => {
                block = if ((r[10] as u32) & (1 << 19)) != 0 {
                    0x102f40b04
                } else {
                    0x102f3e33c
                };
                continue;
            }
            0x102f3e33c => {
                block = if ((r[9] as u32) & (1 << 12)) != 0 {
                    0x102f40b70
                } else {
                    0x102f3e340
                };
                continue;
            }
            0x102f3e340 => {
                block = 0x102f40c00;
                continue;
            }
            0x102f3e344 => {
                r[8] = (27796u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (9508u32 << 16)) as u64;
                r[9] = ((r[2] as u32)
                    .wrapping_mul((r[8] as u32))
                    .wrapping_add((r[1] as u32))) as u64;
                r[10] = ((r[3] as u32) ^ (r[2] as u32)) as u64;
                r[8] = ((r[4] as u32) & 255u32) as u64;
                r[11] = ((r[8] as u32).wrapping_add(363u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[11] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[3] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32) ^ (r[4] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32).rotate_right(23)) as u64;
                r[13] = ((r[12] as u32).rotate_right(2)) as u64;
                r[14] = ((r[9] as u32).rotate_right(22)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32).rotate_right(24)) as u64;
                r[13] = ((r[10] as u32).rotate_right(16)) as u64;
                r[14] = ((r[11] as u32).rotate_right(30)) as u64;
                r[9] = ((r[14] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(22)) as u64;
                r[14] = ((r[9] as u32).rotate_right(3)) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(23)) as u64;
                r[14] = (31342u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294953811u32) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[14] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[14] = ((r[9] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(286u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[15] = (30020u32) as u64;
                r[15] = (((r[15] as u32) & 65535u32) | (50767u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[15] as u32))) as u64;
                r[13] = ((r[13] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(230u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(23)) as u64;
                r[14] = ((r[9] as u32).rotate_right(21)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (13037u32) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = (4294956439u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = (4294967288u32) as u64;
                r[13] = ((r[13] as u32) | !((r[10] as u32) >> 17)) as u64;
                r[14] = (20607u32) as u64;
                r[15] = (4294953422u32) as u64;
                r[16] = (28609u32) as u64;
                block = 0x102f3e458;
            }
            0x102f3e458 => {
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[17] = ((r[11] as u32).rotate_right(8)) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[14] as u32))) as u64;
                r[0] = ((r[12] as u32).wrapping_add((r[15] as u32))) as u64;
                r[9] = ((r[0] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[17] as u32)) as u64;
                r[17] = ((r[9] as u32).rotate_right(9)) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[16] as u32))) as u64;
                r[0] = ((r[11] as u32).wrapping_sub(3571u32)) as u64;
                r[17] = ((r[17] as u32) ^ (r[0] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[17] as u32))) as u64;
                carry = (r[13] as u32).overflowing_add(1u32).1;
                r[13] = ((r[13] as u32).wrapping_add(1u32)) as u64;
                zero = (r[13] as u32) == 0;
                block = if !carry { 0x102f3e458 } else { 0x102f3e490 };
                continue;
            }
            0x102f3e490 => {
                block = if ((r[9] as u32) & (1 << 28)) == 0 {
                    0x102f3e4c4
                } else {
                    0x102f3e494
                };
                continue;
            }
            0x102f3e494 => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(13)) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = (37970u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (41116u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[13] as u32).wrapping_neg()) as u64;
                block = 0x102f3e4c4;
            }
            0x102f3e4c4 => {
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(86u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (21677u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (50688u32 << 16)) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[9] as u32).rotate_right(30)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (50447u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (2602u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(17)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(275u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[9] as u32).rotate_right(22)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (8654u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (19687u32 << 16)) as u64;
                r[9] = ((r[10] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(91u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[12] as u32).rotate_right(26)) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(12)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[8] as u32).rotate_right(26)) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(5)) as u64;
                r[13] = ((r[11] as u32).rotate_right(7)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(17)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3e5a4 => {
                r[8] = (((r[2] as u32) >> 25) & 7u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[10] = (19404u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (48805u32 << 16)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                block = 0x102f3e5bc;
            }
            0x102f3e5bc => {
                r[11] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[3] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[1] as u32)) as u64;
                r[13] = ((r[11] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[3] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[14] = ((r[11] as u32).rotate_right(9)) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = ((r[12] as u32).rotate_right(21)) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[14] = ((r[13] as u32).rotate_right(13)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[14] = ((r[12] as u32).rotate_right(10)) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[1] = ((r[11] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[13] as u32).rotate_right(1)) as u64;
                r[14] = ((r[1] as u32) & 255u32) as u64;
                r[15] = ((r[14] as u32).wrapping_add(492u32)) as u64;
                r[15] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[15] as u32) as u64) as usize]) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[1] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[3] = ((r[11] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[14] as u32).wrapping_add(71u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[4] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f3e5bc } else { 0x102f3e630 };
                continue;
            }
            0x102f3e630 => {
                r[9] = ((r[1] as u32).rotate_right(27)) as u64;
                r[10] = (30485u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = (4294951493u32) as u64;
                r[10] = ((r[3] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[2] as u32))) as u64;
                r[10] = ((r[3] as u32).rotate_right(29)) as u64;
                r[11] = ((r[4] as u32).rotate_right(28)) as u64;
                r[10] = ((r[1] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[4] as u32).wrapping_add((r[3] as u32))) as u64;
                r[12] = ((r[4] as u32) ^ (r[9] as u32).rotate_right(27)) as u64;
                r[13] = ((r[10] as u32).rotate_right(6)) as u64;
                r[14] = ((r[11] as u32).rotate_right(17)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(9)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(21)) as u64;
                r[14] = ((r[11] as u32).rotate_right(10)) as u64;
                r[9] = ((r[14] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(386u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = (27572u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (17850u32 << 16)) as u64;
                r[11] = ((r[12] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[13] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(477u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[12] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[14] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[15] = (21175u32) as u64;
                r[15] = (((r[15] as u32) & 65535u32) | (37619u32 << 16)) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[16] = ((r[10] as u32).wrapping_sub((r[15] as u32))) as u64;
                zero = ((r[9] as u32) & 256u32) == 0;
                r[10] = (if zero { (r[13] as u32) } else { (r[14] as u32) }) as u64;
                r[11] = (if zero { (r[11] as u32) } else { (r[15] as u32) }) as u64;
                r[16] = (if zero { (r[12] as u32) } else { (r[16] as u32) }) as u64;
                block = if ((r[10] as u32) & (1 << 17)) == 0 {
                    0x102f3e774
                } else {
                    0x102f3e70c
                };
                continue;
            }
            0x102f3e70c => {
                r[12] = ((r[16] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32).rotate_right(12)) as u64;
                r[13] = (23755u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (54444u32 << 16)) as u64;
                r[12] = ((r[9] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(3)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(182u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(161u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(489u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[16] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                block = 0x102f3e774;
            }
            0x102f3e774 => {
                r[12] = (((r[9] as u32) >> 9) & 7u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(1u32)) as u64;
                r[13] = (23072u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (16910u32 << 16)) as u64;
                r[14] = (33060u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (55599u32 << 16)) as u64;
                r[15] = (57620u32) as u64;
                r[15] = (((r[15] as u32) & 65535u32) | (6943u32 << 16)) as u64;
                block = 0x102f3e794;
            }
            0x102f3e794 => {
                r[16] = ((r[16] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[16] as u32))) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[16] = ((r[11] as u32).wrapping_add((r[16] as u32))) as u64;
                r[17] = ((r[16] as u32).rotate_right(7)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[17] = ((r[11] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(292u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[17] = ((r[10] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(237u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[11] = ((r[17] as u32).wrapping_add((r[11] as u32))) as u64;
                r[17] = ((r[11] as u32).rotate_right(30)) as u64;
                r[0] = ((r[10] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[0] = ((r[0] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[11] = ((r[0] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[17] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_mul((r[14] as u32))) as u64;
                r[16] = ((r[10] as u32) ^ (r[16] as u32)) as u64;
                r[10] = ((r[17] as u32)
                    .wrapping_mul((r[15] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[17] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[16] = ((r[10] as u32).wrapping_add((r[17] as u32))) as u64;
                carry = (r[12] as u32) >= 1u32;
                r[12] = ((r[12] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[12] as u32) == 0;
                block = if !zero { 0x102f3e794 } else { 0x102f3e808 };
                continue;
            }
            0x102f3e808 => {
                r[8] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[16] as u32) ^ (r[11] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3e814 => {
                r[8] = ((r[2] as u32).wrapping_add((r[1] as u32))) as u64;
                r[9] = ((r[3] as u32).rotate_right(8)) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[2] as u32))) as u64;
                r[9] = (56531u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (39996u32 << 16)) as u64;
                r[11] = ((r[4] as u32)
                    .wrapping_mul((r[9] as u32))
                    .wrapping_add((r[3] as u32))) as u64;
                r[9] = ((r[10] as u32) & 255u32) as u64;
                r[12] = ((r[9] as u32).wrapping_add(76u32)) as u64;
                r[9] = (4360458240u64) as u64;
                r[9] = ((r[9]).wrapping_add(1256u64)) as u64;
                r[12] =
                    (TABLE[((r[9] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[13] = ((r[8] as u32).wrapping_add((r[4] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = (63139u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (16704u32 << 16)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[14] = ((r[13] as u32).rotate_right(8)) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[12] = ((r[8] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(419u32)) as u64;
                r[12] =
                    (TABLE[((r[9] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[12] = ((r[13] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(44u32)) as u64;
                r[13] =
                    (TABLE[((r[9] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[13] as u32) ^ (r[8] as u32)) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = (54861u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (29923u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[8] = ((r[13] as u32) ^ (r[8] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(278u32)) as u64;
                r[13] =
                    (TABLE[((r[9] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (30376u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (6064u32 << 16)) as u64;
                r[10] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (42371u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (41780u32 << 16)) as u64;
                r[13] = ((r[8] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = (15220u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (47746u32 << 16)) as u64;
                r[13] = ((r[11] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[13] = (28962u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (35918u32 << 16)) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[8] as u32).rotate_right(9)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(167u32)) as u64;
                r[13] =
                    (TABLE[((r[9] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[8] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(190u32)) as u64;
                r[13] =
                    (TABLE[((r[9] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32).rotate_right(5)) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(96u32)) as u64;
                r[13] =
                    (TABLE[((r[9] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = (47797u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (9937u32 << 16)) as u64;
                r[13] = ((r[8] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[14] = ((r[10] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(355u32)) as u64;
                r[14] =
                    (TABLE[((r[9] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[13] = (16514u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (21436u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[8] as u32)) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[12] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[11] = (29835u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (4519u32 << 16)) as u64;
                r[11] = ((r[14] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[10] as u32) ^ (r[14] as u32)) as u64;
                r[13] = ((r[8] as u32).rotate_right(8)) as u64;
                r[14] = (4294955424u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294944477u32) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(6)) as u64;
                r[14] = ((r[12] as u32).rotate_right(22)) as u64;
                r[8] = ((r[13] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(10)) as u64;
                r[14] = ((r[10] as u32).rotate_right(21)) as u64;
                r[15] = ((r[8] as u32).rotate_right(30)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[8] as u32).rotate_right(10)) as u64;
                r[15] = ((r[11] as u32).rotate_right(22)) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[13] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[8] = ((r[12] as u32).rotate_right(24)) as u64;
                r[14] = ((r[10] as u32).rotate_right(30)) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_sub(((r[10] as u32) >> 15))) as u64;
                r[12] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[14] = (9488u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (34684u32 << 16)) as u64;
                r[14] = ((r[8] as u32).wrapping_mul((r[14] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[14] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(278u32)) as u64;
                r[9] =
                    (TABLE[((r[9] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[9] = ((r[13] as u32).wrapping_sub((r[9] as u32))) as u64;
                block = 0x102f3ea54;
            }
            0x102f3ea54 => {
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3ea5c => {
                r[8] = ((r[3] as u32).rotate_right(27)) as u64;
                r[9] = ((r[2] as u32) ^ (r[1] as u32)) as u64;
                r[8] = ((r[2] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = ((r[4] as u32).rotate_right(16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[3] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[4] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = (52740u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (58974u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[14] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).rotate_right(16)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = ((r[12] as u32).rotate_right(17)) as u64;
                r[13] = ((r[11] as u32).rotate_right(10)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(19)) as u64;
                r[13] = ((r[8] as u32).rotate_right(8)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = (29306u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (48339u32 << 16)) as u64;
                r[12] = ((r[10] as u32).wrapping_mul((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[11] as u32) ^ (r[9] as u32).rotate_right(17)) as u64;
                r[10] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[13] as u32) & 255u32) as u64;
                r[11] = ((r[8] as u32).wrapping_add(3u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[11] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = (20570u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (9679u32 << 16)) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[15] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[9] as u32) & 7u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(1u32)) as u64;
                r[13] = (46343u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (13207u32 << 16)) as u64;
                r[14] = (19193u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (52328u32 << 16)) as u64;
                r[16] = (65217u32) as u64;
                r[16] = (((r[16] as u32) & 65535u32) | (20460u32 << 16)) as u64;
                r[17] = (28169u32) as u64;
                r[17] = (((r[17] as u32) & 65535u32) | (16229u32 << 16)) as u64;
                block = 0x102f3eb50;
            }
            0x102f3eb50 => {
                r[15] = ((r[15] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[15] as u32))) as u64;
                r[10] = ((r[14] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[0] = ((r[11] as u32) ^ (r[15] as u32)) as u64;
                r[11] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[0] = ((r[0] as u32)
                    .wrapping_mul((r[16] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[15] = ((r[10] as u32) ^ (r[15] as u32)) as u64;
                r[10] = ((r[11] as u32) ^ (r[0] as u32)) as u64;
                r[11] = ((r[0] as u32) ^ (r[15] as u32).rotate_right(14)) as u64;
                r[15] = ((r[10] as u32)
                    .wrapping_mul((r[17] as u32))
                    .wrapping_add((r[15] as u32))) as u64;
                carry = (r[12] as u32) >= 1u32;
                r[12] = ((r[12] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[12] as u32) == 0;
                block = if !zero { 0x102f3eb50 } else { 0x102f3eb88 };
                continue;
            }
            0x102f3eb88 => {
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(196u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[12] = ((r[15] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[13] = (31760u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (9151u32 << 16)) as u64;
                r[11] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(28)) as u64;
                r[14] = ((r[12] as u32).rotate_right(29)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32).rotate_right(26)) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(8)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = (54836u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (57406u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(3)) as u64;
                r[14] = (9908u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294958061u32) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = (26055u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (51124u32 << 16)) as u64;
                r[11] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(99u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                block = 0x102f3ec58;
            }
            0x102f3ec58 => {
                r[8] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f40728;
                continue;
            }
            0x102f3ec60 => {
                r[8] = (((r[2] as u32) >> 24) & 7u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[9] = (4294937490u32) as u64;
                r[10] = (54245u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (42932u32 << 16)) as u64;
                block = 0x102f3ec74;
            }
            0x102f3ec74 => {
                r[11] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[12] = ((r[3] as u32).rotate_right(15)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add(267u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[1] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[3] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32).rotate_right(26)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[1] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[3] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[4] = ((r[11] as u32).wrapping_sub((r[1] as u32))) as u64;
                carry = (r[8] as u32) >= 1u32;
                r[8] = ((r[8] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[8] as u32) == 0;
                block = if !zero { 0x102f3ec74 } else { 0x102f3ecc0 };
                continue;
            }
            0x102f3ecc0 => {
                r[8] = ((r[2] as u32).wrapping_add((r[1] as u32))) as u64;
                r[9] = (57836u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (35854u32 << 16)) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[1] as u32).wrapping_add((r[3] as u32))) as u64;
                r[11] = ((r[4] as u32) & 255u32) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[11] = ((r[11] as u32).wrapping_add(238u32)) as u64;
                r[11] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32) ^ (r[3] as u32)) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[4] as u32))) as u64;
                r[13] = (47939u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (25657u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(224u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = (20788u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (31623u32 << 16)) as u64;
                r[14] = ((r[12] as u32).rotate_right(30)) as u64;
                r[15] = ((r[9] as u32).rotate_right(8)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(13)) as u64;
                r[14] = ((r[11] as u32).rotate_right(16)) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(1)) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_add(2410u32)) as u64;
                r[14] = (4294947906u32) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32).rotate_right(9)) as u64;
                r[13] = (12511u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (44842u32 << 16)) as u64;
                r[13] = ((r[10] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[12] as u32).rotate_right(21)) as u64;
                r[14] = (20606u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (5837u32) as u64;
                r[14] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[14] as u32)) as u64;
                r[14] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[15] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[10] = (((r[9] as u32) >> 12) & 7u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(1u32)) as u64;
                r[11] = (29091u32) as u64;
                r[12] = (30675u32) as u64;
                block = 0x102f3eda4;
            }
            0x102f3eda4 => {
                r[15] = ((r[15] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[16] = ((r[14] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[17] = ((r[13] as u32).rotate_right(27)) as u64;
                r[15] = ((r[17] as u32).wrapping_add((r[15] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[16] as u32))) as u64;
                r[14] = ((r[17] as u32).wrapping_add((r[14] as u32))) as u64;
                r[16] = ((r[13] as u32).rotate_right(26)) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[11] as u32))) as u64;
                r[17] = ((r[14] as u32).wrapping_add((r[12] as u32))) as u64;
                r[15] = ((r[17] as u32) ^ (r[15] as u32)) as u64;
                r[15] = ((r[15] as u32) ^ (r[16] as u32)) as u64;
                r[16] = ((r[13] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[17] = ((r[15] as u32).rotate_right(16)) as u64;
                r[14] = ((r[17] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[17] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[15] as u32)) as u64;
                r[15] = ((r[14] as u32) & 255u32) as u64;
                r[15] = ((r[15] as u32).wrapping_add(68u32)) as u64;
                r[15] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[15] as u32) as u64) as usize]) as u64;
                r[15] = ((r[16] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[16] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[14] = ((r[15] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(194u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[17] = ((r[13] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[13] = ((r[16] as u32).wrapping_add((r[15] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[17] as u32))) as u64;
                r[14] = ((r[16] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[15] = ((r[13] as u32).wrapping_add((r[17] as u32))) as u64;
                carry = (r[10] as u32) >= 1u32;
                r[10] = ((r[10] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[10] as u32) == 0;
                block = if !zero { 0x102f3eda4 } else { 0x102f3ee24 };
                continue;
            }
            0x102f3ee24 => {
                r[8] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[9] = (16972u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (2681u32 << 16)) as u64;
                r[9] = ((r[14] as u32)
                    .wrapping_mul((r[9] as u32))
                    .wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[16] as u32))) as u64;
                r[11] = ((r[15] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(10)) as u64;
                r[13] = (5333u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294953166u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[13] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = (47146u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (37044u32 << 16)) as u64;
                r[13] = ((r[11] as u32).rotate_right(21)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                block = 0x102f40500;
                continue;
            }
            0x102f3ee7c => {
                block = if ((r[2] as u32) & (1 << 22)) == 0 {
                    0x102f3eee4
                } else {
                    0x102f3ee80
                };
                continue;
            }
            0x102f3ee80 => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[3] as u32).wrapping_add((r[1] as u32))) as u64;
                r[10] = ((r[8] as u32).rotate_right(25)) as u64;
                r[11] = ((r[9] as u32).rotate_right(17)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[3] as u32)) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[11] = ((r[8] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(481u32)) as u64;
                r[12] = (4360458240u64) as u64;
                r[12] = ((r[12]).wrapping_add(1256u64)) as u64;
                r[11] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = (3955u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (30647u32 << 16)) as u64;
                r[11] = ((r[9] as u32).wrapping_mul((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(445u32)) as u64;
                r[11] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[1] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[3] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[4] = ((r[1] as u32).wrapping_add((r[8] as u32))) as u64;
                block = 0x102f3eee4;
            }
            0x102f3eee4 => {
                r[8] = ((r[1] as u32) & 255u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(248u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[9] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[2] as u32))) as u64;
                r[10] = ((r[1] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[11] = (177u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (29355u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[9] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(79u32)) as u64;
                r[11] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[12] = ((r[4] as u32).wrapping_add((r[3] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[4] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32).rotate_right(6)) as u64;
                r[13] = ((r[11] as u32).rotate_right(27)) as u64;
                r[14] = (20039u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294961227u32) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[14] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(27)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[14] = ((r[12] as u32).rotate_right(21)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(19)) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = ((r[11] as u32).rotate_right(29)) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[13] = (4294960670u32) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = (4294960547u32) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[14] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32).rotate_right(30)) as u64;
                r[13] = (4119u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (18603u32 << 16)) as u64;
                r[10] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(23)) as u64;
                r[14] = (12771u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294960512u32) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[9] = ((r[14] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(14)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[14] = (11788u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294961070u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(3)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (42670u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (30156u32 << 16)) as u64;
                r[10] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(11)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(456u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32).rotate_right(7)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(410u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[13] = ((r[8] as u32).rotate_right(9)) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = (10756u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (11550u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[9] as u32).rotate_right(22)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = (54780u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (53985u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[12] = (44238u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (15904u32 << 16)) as u64;
                r[8] = ((r[10] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[8] as u32).rotate_right(27)) as u64;
                r[13] = ((r[10] as u32).rotate_right(8)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                block = 0x102f3f098;
            }
            0x102f3f098 => {
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3f0a4 => {
                r[9] = ((r[1] as u32).wrapping_sub((r[2] as u32))) as u64;
                r[10] = ((r[3] as u32) ^ (r[2] as u32)) as u64;
                r[8] = ((r[4] as u32) & 255u32) as u64;
                r[11] = ((r[8] as u32).wrapping_add(118u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[11] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[3] as u32))) as u64;
                r[12] = ((r[4] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = (58433u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (34233u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(322u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[4] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[14] = ((r[10] as u32).rotate_right(12)) as u64;
                r[14] = ((r[14] as u32).wrapping_sub(1766u32)) as u64;
                r[15] = (4294941304u32) as u64;
                r[15] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = ((r[15] as u32) ^ (r[9] as u32)) as u64;
                r[14] = ((r[15] as u32) ^ (r[14] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[14] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[14] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[13] = (54960u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (12914u32 << 16)) as u64;
                r[13] = ((r[11] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(17)) as u64;
                r[14] = (6719u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[9] as u32).wrapping_sub(1153u32)) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(15)) as u64;
                r[14] = ((r[11] as u32).rotate_right(23)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(5)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(16)) as u64;
                r[14] = ((r[10] as u32).rotate_right(21)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(5)) as u64;
                r[14] = (24914u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (24074u32) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[9] as u32) ^ (r[11] as u32).rotate_right(25)) as u64;
                r[9] = ((r[12] as u32).rotate_right(27)) as u64;
                r[14] = (23932u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (24632u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[14] as u32)) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[13] as u32).rotate_right(29)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[12] = (58074u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (16490u32 << 16)) as u64;
                r[12] = ((r[11] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[14] as u32))) as u64;
                block = if ((r[9] as u32) & (1 << 10)) == 0 {
                    0x102f3f254
                } else {
                    0x102f3f1ec
                };
                continue;
            }
            0x102f3f1ec => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(22)) as u64;
                r[14] = (4294945088u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (24596u32) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(2)) as u64;
                r[11] = ((r[11] as u32) ^ (r[10] as u32).rotate_right(22)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(11)) as u64;
                r[14] = ((r[10] as u32).rotate_right(6)) as u64;
                r[12] = ((r[14] as u32).wrapping_add((r[12] as u32))) as u64;
                r[14] = ((r[10] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(469u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = (64471u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (62257u32 << 16)) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                block = 0x102f3f254;
            }
            0x102f3f254 => {
                r[8] = ((r[11] as u32).rotate_right(28)) as u64;
                r[13] = (4294948055u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294941123u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[13] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = (50308u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (12850u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (59876u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (30865u32 << 16)) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[12] as u32).rotate_right(17)) as u64;
                r[13] = ((r[11] as u32).rotate_right(16)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[8] as u32).rotate_right(17)) as u64;
                r[12] = ((r[9] as u32).rotate_right(21)) as u64;
                r[13] = ((r[10] as u32).rotate_right(16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[12] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(22)) as u64;
                r[13] = ((r[8] as u32).rotate_right(14)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[8] as u32).rotate_right(17)) as u64;
                r[12] = (14551u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (39853u32 << 16)) as u64;
                r[8] = ((r[9] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                block = 0x102f3f310;
            }
            0x102f3f310 => {
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3f31c => {
                r[8] = (((r[2] as u32) >> 19) & 7u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[10] = (17501u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (54568u32 << 16)) as u64;
                block = 0x102f3f334;
            }
            0x102f3f334 => {
                r[11] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[3] as u32))) as u64;
                r[13] = ((r[12] as u32) ^ (r[1] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[14] = ((r[12] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(334u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[11] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[14] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[1] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[3] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[1] as u32).rotate_right(30)) as u64;
                r[4] = ((r[14] as u32).wrapping_sub((r[11] as u32))) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f3f334 } else { 0x102f3f378 };
                continue;
            }
            0x102f3f378 => {
                r[9] = (4294967288u32) as u64;
                r[9] = ((r[9] as u32) | !((r[1] as u32) >> 28)) as u64;
                r[10] = (33795u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (44996u32 << 16)) as u64;
                block = 0x102f3f388;
            }
            0x102f3f388 => {
                r[11] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[2] = ((r[2] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[3] = ((r[11] as u32).wrapping_add((r[3] as u32))) as u64;
                r[4] = ((r[2] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                carry = (r[9] as u32).overflowing_add(1u32).1;
                r[9] = ((r[9] as u32).wrapping_add(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !carry { 0x102f3f388 } else { 0x102f3f3a0 };
                continue;
            }
            0x102f3f3a0 => {
                r[9] = ((r[2] as u32).rotate_right(10)) as u64;
                r[10] = ((r[3] as u32).rotate_right(30)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[1] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[2] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[11] = ((r[3] as u32).wrapping_sub((r[4] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(6)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[4] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(20)) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(87u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[14] = ((r[9] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(324u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[13] = (58209u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (42575u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(1u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[13] = (58969u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (45286u32 << 16)) as u64;
                r[11] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32).rotate_right(24)) as u64;
                r[14] = ((r[11] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(72u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[14] = ((r[10] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[15] = (11421u32) as u64;
                r[15] = (((r[15] as u32) & 65535u32) | (59351u32 << 16)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32).rotate_right(24)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(400u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (25627u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (10415u32 << 16)) as u64;
                r[10] = ((r[9] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(22)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(27)) as u64;
                r[14] = (4294953539u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294959323u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[14] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(16)) as u64;
                r[14] = ((r[9] as u32).rotate_right(18)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(8)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[14] = ((r[11] as u32).rotate_right(27)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(5)) as u64;
                r[13] = ((r[13] as u32).wrapping_sub(3522u32)) as u64;
                r[14] = (7509u32) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[14] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(143u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = (19901u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (1786u32 << 16)) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = ((r[9] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(486u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3f534 => {
                r[8] = (((r[2] as u32) >> 6) & 7u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[10] = (15049u32) as u64;
                r[11] = (4294961815u32) as u64;
                r[12] = (4294940956u32) as u64;
                r[13] = (27502u32) as u64;
                r[14] = (4294947934u32) as u64;
                r[15] = (4294939565u32) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                block = 0x102f3f55c;
            }
            0x102f3f55c => {
                r[16] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[17] = ((r[3] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(205u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[1] as u32))) as u64;
                r[0] = ((r[16] as u32).rotate_right(6)) as u64;
                r[0] = ((r[0] as u32).wrapping_add((r[10] as u32))) as u64;
                r[1] = ((r[17] as u32).wrapping_add((r[11] as u32))) as u64;
                r[0] = ((r[1] as u32) ^ (r[0] as u32)) as u64;
                r[0] = ((r[0] as u32).wrapping_add((r[3] as u32))) as u64;
                r[1] = ((r[17] as u32).rotate_right(13)) as u64;
                r[16] = ((r[1] as u32).wrapping_add((r[16] as u32))) as u64;
                r[17] = ((r[17] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[1] = ((r[16] as u32).rotate_right(17)) as u64;
                r[0] = ((r[0] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[1] = ((r[17] as u32).rotate_right(28)) as u64;
                r[3] = ((r[0] as u32).rotate_right(20)) as u64;
                r[16] = ((r[3] as u32).wrapping_add((r[16] as u32))) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[1] as u32))) as u64;
                r[1] = ((r[0] as u32).rotate_right(30)) as u64;
                r[1] = ((r[1] as u32).wrapping_add((r[12] as u32))) as u64;
                r[3] = ((r[16] as u32).wrapping_add((r[13] as u32))) as u64;
                r[1] = ((r[3] as u32) ^ (r[1] as u32)) as u64;
                r[1] = ((r[1] as u32).wrapping_add((r[17] as u32))) as u64;
                r[17] = ((r[1] as u32).rotate_right(31)) as u64;
                r[3] = ((r[0] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[14] as u32))) as u64;
                r[0] = ((r[3] as u32).wrapping_add((r[15] as u32))) as u64;
                r[17] = ((r[17] as u32) ^ (r[0] as u32)) as u64;
                r[4] = ((r[17] as u32).wrapping_add((r[16] as u32))) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f3f55c } else { 0x102f3f5dc };
                continue;
            }
            0x102f3f5dc => {
                r[9] = (31239u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (7470u32 << 16)) as u64;
                r[9] = ((r[1] as u32).wrapping_mul((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[2] as u32)) as u64;
                r[10] = ((r[1] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[11] = ((r[4] as u32).rotate_right(22)) as u64;
                r[12] = ((r[3] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = (21343u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (62809u32 << 16)) as u64;
                r[11] = ((r[9] as u32).wrapping_mul((r[11] as u32))) as u64;
                r[13] = ((r[4] as u32) ^ (r[11] as u32)) as u64;
                r[14] = ((r[12] as u32).rotate_right(21)) as u64;
                r[11] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[9] = ((r[14] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[11] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(149u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[14] = ((r[13] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = (((r[9] as u32) >> 8) & 7u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(1u32)) as u64;
                r[13] = (1208u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (18998u32 << 16)) as u64;
                block = 0x102f3f63c;
            }
            0x102f3f63c => {
                r[14] = ((r[14] as u32) ^ (r[9] as u32)) as u64;
                r[15] = ((r[12] as u32).rotate_right(29)) as u64;
                r[16] = ((r[14] as u32).rotate_right(8)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[12] = ((r[14] as u32) ^ (r[12] as u32)) as u64;
                r[15] = ((r[11] as u32) & 255u32) as u64;
                r[15] = ((r[15] as u32).wrapping_add(114u32)) as u64;
                r[15] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[15] as u32) as u64) as usize]) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[15] = ((r[12] as u32).rotate_right(19)) as u64;
                r[16] = ((r[14] as u32).rotate_right(24)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[15] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[16] as u32))) as u64;
                r[15] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[15] as u32) ^ (r[12] as u32)) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[15] = ((r[11] as u32) & 255u32) as u64;
                r[15] = ((r[15] as u32).wrapping_add(110u32)) as u64;
                r[15] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[15] as u32) as u64) as usize]) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[15] as u32))) as u64;
                carry = (r[10] as u32) >= 1u32;
                r[10] = ((r[10] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[10] as u32) == 0;
                block = if !zero { 0x102f3f63c } else { 0x102f3f6a0 };
                continue;
            }
            0x102f3f6a0 => {
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[12] as u32).rotate_right(23)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[12] = (1022u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (36085u32 << 16)) as u64;
                r[12] = ((r[9] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(369u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(117u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = (3788u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (35823u32 << 16)) as u64;
                r[13] = ((r[9] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(61u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[13] = (23363u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (23746u32 << 16)) as u64;
                r[13] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[13] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(455u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[14] = ((r[11] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(70u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[15] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[9] as u32).rotate_right(24)) as u64;
                r[16] = ((r[12] as u32).rotate_right(21)) as u64;
                r[10] = ((r[16] as u32).wrapping_add((r[10] as u32))) as u64;
                r[16] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[12] as u32).rotate_right(13)) as u64;
                r[11] = (28018u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (4294940092u32) as u64;
                r[11] = ((r[15] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[16] as u32).rotate_right(14)) as u64;
                r[12] = (4294936756u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (4294950395u32) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[15] as u32)) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[10] as u32).rotate_right(12)) as u64;
                r[13] = ((r[9] as u32).rotate_right(2)) as u64;
                r[13] = ((r[16] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_sub((r[12] as u32))) as u64;
                block = if ((r[9] as u32) & (1 << 1)) == 0 {
                    0x102f40c00
                } else {
                    0x102f3f7a0
                };
                continue;
            }
            0x102f3f7a0 => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(376u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[8] as u32).rotate_right(18)) as u64;
                r[13] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[12] as u32).rotate_right(10)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[13] as u32).rotate_right(30)) as u64;
                r[11] = (4294948192u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (4294940614u32) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_sub((r[10] as u32))) as u64;
                block = 0x102f40c00;
                continue;
            }
            0x102f3f7fc => {
                r[8] = (((r[2] as u32) >> 17) & 7u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[10] = (6013u32) as u64;
                r[11] = (7161u32) as u64;
                r[12] = (18942u32) as u64;
                r[13] = (25220u32) as u64;
                r[14] = (15835u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (21136u32 << 16)) as u64;
                r[15] = (31163u32) as u64;
                r[15] = (((r[15] as u32) & 65535u32) | (1246u32 << 16)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                block = 0x102f3f82c;
            }
            0x102f3f82c => {
                r[16] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[17] = ((r[1] as u32) ^ (r[3] as u32)) as u64;
                r[0] = ((r[16] as u32).rotate_right(1)) as u64;
                r[0] = ((r[0] as u32).wrapping_add((r[10] as u32))) as u64;
                r[1] = ((r[17] as u32).wrapping_add((r[11] as u32))) as u64;
                r[0] = ((r[1] as u32) ^ (r[0] as u32)) as u64;
                r[0] = ((r[0] as u32).wrapping_add((r[3] as u32))) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[1] = ((r[16] as u32).rotate_right(4)) as u64;
                r[17] = ((r[17] as u32).wrapping_sub((r[0] as u32))) as u64;
                r[0] = ((r[0] as u32).wrapping_add((r[1] as u32))) as u64;
                r[1] = ((r[17] as u32).rotate_right(6)) as u64;
                r[1] = ((r[1] as u32).wrapping_add((r[12] as u32))) as u64;
                r[3] = ((r[0] as u32).wrapping_add((r[13] as u32))) as u64;
                r[1] = ((r[1] as u32) ^ (r[3] as u32)) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[1] = ((r[0] as u32).rotate_right(8)) as u64;
                r[3] = ((r[16] as u32).rotate_right(19)) as u64;
                r[17] = ((r[17] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[0] = ((r[17] as u32).wrapping_add((r[0] as u32))) as u64;
                r[0] = ((r[0] as u32).wrapping_add((r[3] as u32))) as u64;
                r[1] = ((r[17] as u32).wrapping_add((r[14] as u32))) as u64;
                r[16] = ((r[16] as u32) ^ (r[1] as u32)) as u64;
                r[17] = ((r[0] as u32).wrapping_add((r[17] as u32))) as u64;
                r[1] = ((r[16] as u32) & 255u32) as u64;
                r[1] = ((r[1] as u32).wrapping_add(82u32)) as u64;
                r[1] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[1] as u32) as u64) as usize]) as u64;
                r[0] = ((r[0] as u32).wrapping_add((r[1] as u32))) as u64;
                r[1] = ((r[17] as u32).wrapping_add((r[15] as u32))) as u64;
                r[16] = ((r[1] as u32) ^ (r[16] as u32)) as u64;
                r[1] = ((r[16] as u32).wrapping_add((r[0] as u32))) as u64;
                r[1] = ((r[1] as u32) ^ (r[17] as u32)) as u64;
                r[3] = ((r[0] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[4] = ((r[1] as u32).wrapping_add((r[16] as u32))) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f3f82c } else { 0x102f3f8bc };
                continue;
            }
            0x102f3f8bc => {
                r[9] = ((r[1] as u32) ^ (r[2] as u32)) as u64;
                r[10] = ((r[3] as u32).rotate_right(10)) as u64;
                r[11] = (4294950334u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (4294942426u32) as u64;
                r[11] = ((r[4] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[4] as u32) ^ (r[9] as u32).rotate_right(21)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[1] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[4] as u32) ^ (r[3] as u32)) as u64;
                r[14] = (9438u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (40905u32 << 16)) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[9] = ((r[14] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[14] = (44103u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (54450u32 << 16)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[1] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(488u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[14] = ((r[13] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[15] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32).rotate_right(7)) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = (7184u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (7240u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[14] = ((r[9] as u32).rotate_right(14)) as u64;
                r[15] = ((r[13] as u32).rotate_right(9)) as u64;
                r[15] = ((r[11] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[14] = ((r[15] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = (15462u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (59557u32 << 16)) as u64;
                r[10] = ((r[12] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(16)) as u64;
                r[13] = (4294936233u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294947996u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(246u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(31)) as u64;
                r[13] = ((r[13] as u32).wrapping_sub(1282u32)) as u64;
                r[14] = (4294950570u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = (3286u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (22754u32 << 16)) as u64;
                r[10] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[14] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(332u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[8] = ((r[14] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = (18013u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (61813u32 << 16)) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                block = 0x102f40c00;
                continue;
            }
            0x102f3fa30 => {
                r[8] = ((r[2] as u32) ^ (r[1] as u32)) as u64;
                r[9] = ((r[3] as u32) ^ (r[2] as u32)) as u64;
                r[10] = ((r[4] as u32).rotate_right(11)) as u64;
                r[11] = ((r[8] as u32).rotate_right(6)) as u64;
                r[11] = ((r[3] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[8] as u32) ^ (r[4] as u32)) as u64;
                r[12] = ((r[9] as u32).rotate_right(24)) as u64;
                r[13] = (20818u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (12988u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[8] = ((r[11] as u32).rotate_right(3)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[13] = ((r[13] as u32).wrapping_add(285u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[13] = (45249u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (1839u32 << 16)) as u64;
                r[13] = ((r[11] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = (18099u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (7805u32 << 16)) as u64;
                r[13] = ((r[9] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = (59150u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (49482u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[14] = ((r[11] as u32).rotate_right(2)) as u64;
                r[15] = ((r[12] as u32).rotate_right(14)) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[12] as u32).rotate_right(25)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32).rotate_right(11)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[9] as u32) >> 29) as u64;
                r[13] = ((r[13] as u32).wrapping_add(1u32)) as u64;
                block = 0x102f3fb0c;
            }
            0x102f3fb0c => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[14] = ((r[12] as u32).rotate_right(7)) as u64;
                r[15] = ((r[11] as u32).rotate_right(20)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[14] = ((r[10] as u32).rotate_right(5)) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[15] as u32))) as u64;
                r[12] = ((r[14] as u32) ^ (r[12] as u32)) as u64;
                carry = (r[13] as u32) >= 1u32;
                r[13] = ((r[13] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[13] as u32) == 0;
                block = if !zero { 0x102f3fb0c } else { 0x102f3fb34 };
                continue;
            }
            0x102f3fb34 => {
                r[13] = (((r[11] as u32) >> 6) & 7u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(1u32)) as u64;
                block = 0x102f3fb3c;
            }
            0x102f3fb3c => {
                r[14] = ((r[10] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(457u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                carry = (r[13] as u32) >= 1u32;
                r[13] = ((r[13] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[13] as u32) == 0;
                block = if !zero { 0x102f3fb3c } else { 0x102f3fb64 };
                continue;
            }
            0x102f3fb64 => {
                r[8] = ((r[10] as u32).rotate_right(19)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = (25614u32) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294935375u32) as u64;
                r[13] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[11] as u32).rotate_right(9)) as u64;
                r[10] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(7)) as u64;
                r[13] = (4294946593u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4294960602u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[9] = (33279u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (2481u32 << 16)) as u64;
                r[9] = ((r[8] as u32).wrapping_mul((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[11] = (47021u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (56189u32 << 16)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[10] as u32).rotate_right(30)) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[8] as u32) >> 30) as u64;
                r[10] = ((r[10] as u32).wrapping_add(1u32)) as u64;
                r[12] = (30728u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (225u32 << 16)) as u64;
                block = 0x102f3fbf8;
            }
            0x102f3fbf8 => {
                r[13] = ((r[13] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[9] as u32).rotate_right(3)) as u64;
                r[14] = ((r[13] as u32).rotate_right(2)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[14] as u32) ^ (r[9] as u32)) as u64;
                r[14] = ((r[13] as u32).rotate_right(22)) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[13] as u32).wrapping_sub((r[9] as u32))) as u64;
                carry = (r[10] as u32) >= 1u32;
                r[10] = ((r[10] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[10] as u32) == 0;
                block = if !zero { 0x102f3fbf8 } else { 0x102f3fc3c };
                continue;
            }
            0x102f3fc3c => {
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                block = 0x102f3fc40;
            }
            0x102f3fc40 => {
                r[9] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3fc48 => {
                r[8] = ((r[2] as u32).rotate_right(29)) as u64;
                r[9] = ((r[3] as u32).rotate_right(19)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[1] as u32))) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[8] = ((r[4] as u32) & 255u32) as u64;
                r[10] = ((r[8] as u32).wrapping_add(331u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[11] = ((r[3] as u32).wrapping_add((r[2] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[3] as u32)) as u64;
                r[12] = ((r[9] as u32).rotate_right(19)) as u64;
                r[13] = ((r[11] as u32).rotate_right(9)) as u64;
                r[13] = ((r[4] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(2)) as u64;
                r[14] = ((r[12] as u32).rotate_right(18)) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = (15977u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (36856u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(22)) as u64;
                r[14] = ((r[12] as u32).rotate_right(30)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = (34851u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (44109u32 << 16)) as u64;
                r[12] = ((r[9] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(22)) as u64;
                r[12] = ((r[14] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = (64500u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (11415u32 << 16)) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[14] = ((r[10] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(107u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[10] as u32).rotate_right(28)) as u64;
                r[13] = (23473u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (4582u32) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = (65220u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (46428u32 << 16)) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[13] = (28454u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (63878u32 << 16)) as u64;
                r[11] = ((r[12] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(495u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (56943u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (59647u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(19)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(30)) as u64;
                r[14] = ((r[10] as u32).rotate_right(20)) as u64;
                r[11] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32).rotate_right(15)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(7)) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(195u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(298u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = (12161u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (7914u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(73u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[11] as u32).rotate_right(12)) as u64;
                r[13] = ((r[8] as u32).rotate_right(10)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = (9117u32) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = (21419u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(20)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[8] as u32).rotate_right(12)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = ((r[10] as u32).rotate_right(1)) as u64;
                r[14] = ((r[14] as u32).wrapping_add(1370u32)) as u64;
                r[15] = ((r[12] as u32).wrapping_sub(151u32)) as u64;
                r[14] = ((r[15] as u32) ^ (r[14] as u32)) as u64;
                r[8] = ((r[14] as u32).wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[10] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = (17875u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (16147u32 << 16)) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[8] = ((r[13] as u32) ^ (r[8] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f3fec0 => {
                r[8] = (((r[2] as u32) >> 1) & 7u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[10] = (4294959147u32) as u64;
                r[11] = (21074u32) as u64;
                r[12] = (64844u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (23836u32 << 16)) as u64;
                r[13] = (37693u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (29802u32 << 16)) as u64;
                block = 0x102f3fee8;
            }
            0x102f3fee8 => {
                r[14] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[15] = ((r[3] as u32) & 255u32) as u64;
                r[15] = ((r[15] as u32).wrapping_add(25u32)) as u64;
                r[15] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[15] as u32) as u64) as usize]) as u64;
                r[15] = ((r[1] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[16] = ((r[3] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[17] = ((r[16] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[14] = ((r[15] as u32) ^ (r[14] as u32)) as u64;
                r[15] = ((r[17] as u32).wrapping_add((r[14] as u32))) as u64;
                r[17] = ((r[15] as u32).wrapping_add((r[16] as u32))) as u64;
                r[14] = ((r[17] as u32) ^ (r[14] as u32)) as u64;
                r[16] = ((r[15] as u32) ^ (r[16] as u32)) as u64;
                r[15] = ((r[14] as u32) ^ (r[15] as u32)) as u64;
                r[16] = ((r[15] as u32).wrapping_add((r[16] as u32))) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[17] = ((r[14] as u32).rotate_right(22)) as u64;
                r[17] = ((r[17] as u32).wrapping_add((r[10] as u32))) as u64;
                r[0] = ((r[16] as u32).wrapping_add((r[11] as u32))) as u64;
                r[15] = ((r[0] as u32) ^ (r[15] as u32)) as u64;
                r[15] = ((r[15] as u32) ^ (r[17] as u32)) as u64;
                r[17] = ((r[16] as u32).wrapping_mul((r[12] as u32))) as u64;
                r[14] = ((r[14] as u32) ^ (r[17] as u32)) as u64;
                r[17] = ((r[15] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[1] = ((r[17] as u32) ^ (r[16] as u32)) as u64;
                r[3] = ((r[15] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[15] = ((r[1] as u32).rotate_right(9)) as u64;
                r[4] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f3fee8 } else { 0x102f3ff5c };
                continue;
            }
            0x102f3ff5c => {
                block = if ((r[1] as u32) & (1 << 27)) == 0 {
                    0x102f3ffd4
                } else {
                    0x102f3ff60
                };
                continue;
            }
            0x102f3ff60 => {
                r[9] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[10] = ((r[3] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(80u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[2] as u32)) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[3] as u32))) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = (47481u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (24923u32 << 16)) as u64;
                r[9] = ((r[10] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[12] = (58448u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (43605u32 << 16)) as u64;
                r[12] = ((r[11] as u32).wrapping_mul((r[12] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[2] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[12] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(207u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[3] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[4] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f3ffd4;
            }
            0x102f3ffd4 => {
                r[9] = (53877u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (5154u32 << 16)) as u64;
                r[9] = ((r[2] as u32)
                    .wrapping_mul((r[9] as u32))
                    .wrapping_add((r[1] as u32))) as u64;
                r[11] = ((r[3] as u32).wrapping_add((r[2] as u32))) as u64;
                r[12] = ((r[4] as u32).wrapping_add((r[3] as u32))) as u64;
                r[10] = (63774u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (15351u32 << 16)) as u64;
                r[13] = ((r[9] as u32)
                    .wrapping_mul((r[10] as u32))
                    .wrapping_add((r[4] as u32))) as u64;
                r[10] = ((r[11] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(83u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[9] = (40147u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (56150u32 << 16)) as u64;
                r[14] = ((r[13] as u32).rotate_right(29)) as u64;
                r[15] = ((r[10] as u32).rotate_right(22)) as u64;
                r[9] = ((r[12] as u32)
                    .wrapping_mul((r[9] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[15] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[10] as u32).rotate_right(19)) as u64;
                r[12] = ((r[13] as u32).wrapping_sub((r[12] as u32))) as u64;
                block = if ((r[9] as u32) & (1 << 16)) == 0 {
                    0x102f40c00
                } else {
                    0x102f4002c
                };
                continue;
            }
            0x102f4002c => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[11] as u32).rotate_right(25)) as u64;
                r[14] = ((r[12] as u32).rotate_right(26)) as u64;
                r[10] = ((r[14] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[10] as u32).rotate_right(22)) as u64;
                r[14] = ((r[11] as u32).rotate_right(30)) as u64;
                r[12] = ((r[14] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(5)) as u64;
                r[14] = (32406u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (4294953844u32) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[14] as u32) ^ (r[13] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32).rotate_right(16)) as u64;
                r[13] = ((r[11] as u32).rotate_right(8)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(6u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = (13403u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (40548u32 << 16)) as u64;
                block = 0x102f40098;
            }
            0x102f40098 => {
                r[8] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[12] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                block = 0x102f40c00;
                continue;
            }
            0x102f400a4 => {
                r[9] = ((r[2] as u32).wrapping_add((r[1] as u32))) as u64;
                r[8] = ((r[3] as u32) & 255u32) as u64;
                r[10] = ((r[8] as u32).wrapping_add(378u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32) ^ (r[2] as u32)) as u64;
                r[11] = ((r[4] as u32).wrapping_add((r[3] as u32))) as u64;
                r[12] = (19407u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (25446u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32) ^ (r[4] as u32)) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32).rotate_right(27)) as u64;
                r[13] = (11130u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (38665u32 << 16)) as u64;
                r[10] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32).rotate_right(4)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32).rotate_right(19)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(30)) as u64;
                r[14] = (4294961064u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (9400u32) as u64;
                r[14] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(433u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(9)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = (6998u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (44198u32 << 16)) as u64;
                r[9] = ((r[10] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[11] as u32).rotate_right(1)) as u64;
                r[13] = (60372u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (48237u32 << 16)) as u64;
                r[13] = ((r[12] as u32).wrapping_mul((r[13] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[13] as u32)) as u64;
                r[13] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32).rotate_right(4)) as u64;
                r[14] = (48049u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (20339u32 << 16)) as u64;
                r[14] = ((r[11] as u32)
                    .wrapping_mul((r[14] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[12] as u32) ^ (r[10] as u32).rotate_right(4)) as u64;
                r[12] = ((r[14] as u32).rotate_right(22)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[14] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = (46634u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (50193u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(84u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[14] = ((r[10] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(48u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[15] = ((r[11] as u32) ^ (r[14] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[14] as u32)) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[15] as u32))) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[10] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[14] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[13] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(313u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[12] = ((r[14] as u32).wrapping_sub((r[12] as u32))) as u64;
                block = if ((r[9] as u32) & (1 << 16)) == 0 {
                    0x102f40288
                } else {
                    0x102f40208
                };
                continue;
            }
            0x102f40208 => {
                r[11] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32).rotate_right(13)) as u64;
                r[12] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[13] = (4294958773u32) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = (10172u32) as u64;
                r[14] = ((r[12] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[14] = ((r[12] as u32).rotate_right(1)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_neg()) as u64;
                r[13] = ((r[13] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(359u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[14] = (35042u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (6646u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_neg()) as u64;
                r[10] = ((r[10] as u32)
                    .wrapping_mul((r[14] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(404u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32).wrapping_sub((r[8] as u32))) as u64;
                block = 0x102f40288;
            }
            0x102f40288 => {
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[8] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f40294 => {
                block = if ((r[2] as u32) & (1 << 0)) == 0 {
                    0x102f40310
                } else {
                    0x102f40298
                };
                continue;
            }
            0x102f40298 => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[1] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[10] = (28709u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (29566u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[9] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(219u32)) as u64;
                r[11] = (4360458240u64) as u64;
                r[11] = ((r[11]).wrapping_add(1256u64)) as u64;
                r[10] =
                    (TABLE[((r[11] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[12] = ((r[3] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[12] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(164u32)) as u64;
                r[10] =
                    (TABLE[((r[11] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[10] = ((r[9] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(425u32)) as u64;
                r[10] =
                    (TABLE[((r[11] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[11] = (65316u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (31738u32 << 16)) as u64;
                r[11] = ((r[8] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[1] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[8] as u32).rotate_right(26)) as u64;
                r[3] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[1] as u32).rotate_right(3)) as u64;
                r[10] = ((r[3] as u32).rotate_right(29)) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[4] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                block = 0x102f40310;
            }
            0x102f40310 => {
                r[8] = (((r[1] as u32) >> 25) & 7u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(1u32)) as u64;
                r[10] = (5378u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (21687u32 << 16)) as u64;
                r[11] = (18857u32) as u64;
                r[12] = (52938u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (21686u32 << 16)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[13] = (11092u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (29920u32 << 16)) as u64;
                block = 0x102f4033c;
            }
            0x102f4033c => {
                r[14] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[15] = ((r[2] as u32) ^ (r[3] as u32).rotate_right(8)) as u64;
                r[16] = ((r[3] as u32).wrapping_add((r[14] as u32))) as u64;
                r[17] = ((r[16] as u32).wrapping_add((r[10] as u32))) as u64;
                r[0] = ((r[15] as u32).rotate_right(29)) as u64;
                r[0] = ((r[0] as u32).wrapping_add((r[11] as u32))) as u64;
                r[16] = ((r[16] as u32).wrapping_add((r[12] as u32))) as u64;
                r[16] = ((r[0] as u32) ^ (r[16] as u32)) as u64;
                r[14] = ((r[16] as u32).wrapping_add((r[14] as u32))) as u64;
                r[16] = ((r[14] as u32).wrapping_add((r[17] as u32))) as u64;
                r[15] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                r[16] = ((r[17] as u32).wrapping_sub((r[14] as u32))) as u64;
                r[14] = ((r[14] as u32) ^ (r[15] as u32).rotate_right(31)) as u64;
                r[17] = ((r[16] as u32).rotate_right(23)) as u64;
                r[15] = ((r[15] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[17] = ((r[14] as u32).rotate_right(12)) as u64;
                r[17] = ((r[17] as u32).wrapping_sub(3619u32)) as u64;
                r[0] = ((r[15] as u32).wrapping_add(436u32)) as u64;
                r[17] = ((r[17] as u32) ^ (r[0] as u32)) as u64;
                r[16] = ((r[16] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[17] = ((r[16] as u32).wrapping_add((r[15] as u32))) as u64;
                r[14] = ((r[17] as u32) ^ (r[14] as u32)) as u64;
                r[15] = ((r[16] as u32) ^ (r[15] as u32)) as u64;
                r[16] = ((r[14] as u32) ^ (r[16] as u32)) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[15] as u32))) as u64;
                r[17] = ((r[16] as u32) & 255u32) as u64;
                r[17] = ((r[17] as u32).wrapping_add(255u32)) as u64;
                r[17] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[17] as u32) as u64) as usize]) as u64;
                r[14] = ((r[14] as u32).wrapping_sub((r[16] as u32))) as u64;
                r[2] = ((r[15] as u32).wrapping_sub((r[17] as u32))) as u64;
                r[15] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[3] = ((r[15] as u32) ^ (r[16] as u32)) as u64;
                r[4] = ((r[14] as u32).wrapping_add((r[2] as u32))) as u64;
                carry = (r[9] as u32) >= 1u32;
                r[9] = ((r[9] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[9] as u32) == 0;
                block = if !zero { 0x102f4033c } else { 0x102f403c8 };
                continue;
            }
            0x102f403c8 => {
                block = if ((r[2] as u32) & (1 << 2)) == 0 {
                    0x102f40430
                } else {
                    0x102f403cc
                };
                continue;
            }
            0x102f403cc => {
                r[9] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[10] = ((r[9] as u32).rotate_right(17)) as u64;
                r[11] = ((r[1] as u32) ^ (r[3] as u32).rotate_right(28)) as u64;
                r[12] = (4866u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (25275u32) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[3] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[12] = (45842u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (30504u32 << 16)) as u64;
                r[9] = ((r[11] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(73u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[9] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[10] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(17u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[1] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[3] = ((r[10] as u32).wrapping_sub((r[1] as u32))) as u64;
                r[4] = ((r[1] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f40430;
            }
            0x102f40430 => {
                r[9] = ((r[1] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(332u32)) as u64;
                r[9] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[2] as u32)) as u64;
                r[10] = ((r[3] as u32).wrapping_add((r[1] as u32))) as u64;
                r[11] = ((r[4] as u32).wrapping_add((r[3] as u32))) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(163u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32) ^ (r[4] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(149u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = (13546u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (56268u32 << 16)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = (37164u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (43131u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(328u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                r[9] = (45112u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (37730u32 << 16)) as u64;
                r[9] = ((r[11] as u32)
                    .wrapping_mul((r[9] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (32419u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (63521u32 << 16)) as u64;
                r[11] = ((r[8] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[12] = (5268u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (3951u32 << 16)) as u64;
                r[9] = ((r[10] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[9] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[12] = ((r[8] as u32).rotate_right(23)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = (58480u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (41589u32 << 16)) as u64;
                r[8] = ((r[9] as u32)
                    .wrapping_mul((r[12] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = (8693u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (26788u32 << 16)) as u64;
                r[13] = ((r[11] as u32).rotate_right(22)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                block = 0x102f40500;
            }
            0x102f40500 => {
                r[8] = ((r[8] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f40504;
            }
            0x102f40504 => {
                r[9] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f4050c => {
                r[8] = ((r[2] as u32) & 255u32) as u64;
                r[9] = ((r[8] as u32).wrapping_add(426u32)) as u64;
                r[8] = (4360458240u64) as u64;
                r[8] = ((r[8]).wrapping_add(1256u64)) as u64;
                r[9] = (TABLE[((r[8] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[9] = ((r[9] as u32) ^ (r[1] as u32)) as u64;
                r[10] = (26428u32) as u64;
                r[10] = (((r[10] as u32) & 65535u32) | (12703u32 << 16)) as u64;
                r[10] = ((r[3] as u32).wrapping_mul((r[10] as u32))) as u64;
                r[10] = ((r[10] as u32) ^ (r[2] as u32)) as u64;
                r[11] = ((r[3] as u32).wrapping_sub((r[4] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[4] as u32))) as u64;
                r[13] = (54264u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (11150u32 << 16)) as u64;
                r[10] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[3] as u32))) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[13] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(2)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[10] as u32).rotate_right(17)) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32).rotate_right(25)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = (58396u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (5617u32 << 16)) as u64;
                r[13] = ((r[9] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = ((r[11] as u32) & 255u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add(14u32)) as u64;
                r[14] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[14] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[12] as u32).rotate_right(16)) as u64;
                r[15] = (27710u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = (38491u32) as u64;
                r[15] = (((r[15] as u32) & 65535u32) | (5617u32 << 16)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[15] as u32))) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[13] as u32).rotate_right(16)) as u64;
                r[15] = ((r[10] as u32).rotate_right(27)) as u64;
                r[9] = ((r[9] as u32) ^ (r[14] as u32)) as u64;
                r[12] = ((r[15] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[14] = ((r[9] as u32).rotate_right(30)) as u64;
                r[15] = ((r[11] as u32).rotate_right(3)) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = ((r[14] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[12] as u32).rotate_right(30)) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[16] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[10] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[9] = ((r[15] as u32) ^ (r[12] as u32).rotate_right(22)) as u64;
                r[11] = ((r[12] as u32) ^ (r[16] as u32)) as u64;
                r[12] = ((r[10] as u32) ^ (r[16] as u32)) as u64;
                block = if ((r[9] as u32) & (1 << 5)) == 0 {
                    0x102f406a4
                } else {
                    0x102f40608
                };
                continue;
            }
            0x102f40608 => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[13] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[13] as u32).rotate_right(25)) as u64;
                r[14] = (5759u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = (13601u32) as u64;
                r[14] = ((r[11] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = (45932u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (44316u32 << 16)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(370u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[13] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = (21447u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (20457u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[12] = (44089u32) as u64;
                r[12] = (((r[12] as u32) & 65535u32) | (45078u32 << 16)) as u64;
                r[11] = ((r[12] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[11] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(187u32)) as u64;
                r[12] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[13] = ((r[13] as u32) ^ (r[10] as u32)) as u64;
                r[12] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[13] as u32).rotate_right(3)) as u64;
                r[11] = (13169u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (33676u32 << 16)) as u64;
                r[11] = ((r[12] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[13] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                block = 0x102f406a4;
            }
            0x102f406a4 => {
                r[13] = (((r[10] as u32) >> 13) & 7u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(1u32)) as u64;
                r[14] = (62412u32) as u64;
                r[14] = (((r[14] as u32) & 65535u32) | (43248u32 << 16)) as u64;
                r[15] = (35262u32) as u64;
                r[15] = (((r[15] as u32) & 65535u32) | (49214u32 << 16)) as u64;
                block = 0x102f406bc;
            }
            0x102f406bc => {
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32).rotate_right(16)) as u64;
                r[16] = ((r[12] as u32) & 255u32) as u64;
                r[16] = ((r[16] as u32).wrapping_add(173u32)) as u64;
                r[16] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[16] as u32) as u64) as usize]) as u64;
                r[11] = ((r[16] as u32).wrapping_add((r[11] as u32))) as u64;
                r[16] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[12] = ((r[16] as u32) ^ (r[12] as u32)) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[16] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[16] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32).rotate_right(9)) as u64;
                r[16] = ((r[9] as u32).wrapping_mul((r[14] as u32))) as u64;
                r[12] = ((r[16] as u32) ^ (r[12] as u32)) as u64;
                r[16] = ((r[11] as u32).wrapping_mul((r[15] as u32))) as u64;
                r[9] = ((r[16] as u32) ^ (r[9] as u32)) as u64;
                r[16] = ((r[12] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[16] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                carry = (r[13] as u32) >= 1u32;
                r[13] = ((r[13] as u32).wrapping_sub(1u32)) as u64;
                zero = (r[13] as u32) == 0;
                block = if !zero { 0x102f406bc } else { 0x102f40724 };
                continue;
            }
            0x102f40724 => {
                r[8] = ((r[9] as u32) ^ (r[10] as u32)) as u64;
                block = 0x102f40728;
            }
            0x102f40728 => {
                r[9] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f40730 => {
                r[8] = (47757u32) as u64;
                r[8] = (((r[8] as u32) & 65535u32) | (47928u32 << 16)) as u64;
                r[8] = ((r[3] as u32).wrapping_mul((r[8] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[3] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[11] = ((r[3] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[11] = (58905u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (58154u32 << 16)) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[9] = ((r[11] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[9] as u32).rotate_right(31)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[10] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(269u32)) as u64;
                r[12] = (4360458240u64) as u64;
                r[12] = ((r[12]).wrapping_add(1256u64)) as u64;
                r[11] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[12] = ((r[8] as u32).rotate_right(28)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = ((r[9] as u32).rotate_right(31)) as u64;
                r[10] = ((r[12] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(18)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[12] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[8] as u32).rotate_right(31)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[8] as u32).rotate_right(8)) as u64;
                r[12] = (21170u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = (30874u32) as u64;
                r[12] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[8] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[10] as u32).rotate_right(20)) as u64;
                r[12] = ((r[11] as u32).rotate_right(12)) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[8] as u32).wrapping_neg()) as u64;
                r[10] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[11] = (63358u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (7228u32 << 16)) as u64;
                r[2] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[3] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[9] = ((r[2] as u32).rotate_right(30)) as u64;
                r[4] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                block = if ((r[2] as u32) & (1 << 16)) == 0 {
                    0x102f3a088
                } else {
                    0x102f40800
                };
                continue;
            }
            0x102f40800 => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[3] as u32) ^ (r[1] as u32)) as u64;
                r[10] = ((r[8] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(31u32)) as u64;
                r[11] = (4360458240u64) as u64;
                r[11] = ((r[11]).wrapping_add(1256u64)) as u64;
                r[10] =
                    (TABLE[((r[11] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[10] = ((r[3] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = (42611u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (2190u32 << 16)) as u64;
                r[11] = ((r[9] as u32).wrapping_add((r[11] as u32))) as u64;
                r[8] = ((r[8] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[8] as u32).wrapping_add((r[9] as u32))) as u64;
                r[1] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[3] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[4] = ((r[8] as u32).wrapping_sub((r[1] as u32))) as u64;
                block = if ((r[1] as u32) & (1 << 25)) == 0 {
                    0x102f3a08c
                } else {
                    0x102f40844
                };
                continue;
            }
            0x102f40844 => {
                r[8] = ((r[4] as u32) ^ (r[1] as u32)) as u64;
                r[9] = ((r[2] as u32).wrapping_sub((r[3] as u32))) as u64;
                r[10] = ((r[8] as u32).rotate_right(28)) as u64;
                r[10] = ((r[3] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[9] as u32).rotate_right(31)) as u64;
                r[12] = (27976u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_add(1418u32)) as u64;
                r[8] = ((r[11] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[8] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[8] as u32) & 255u32) as u64;
                r[11] = ((r[11] as u32).wrapping_add(34u32)) as u64;
                r[12] = (4360458240u64) as u64;
                r[12] = ((r[12]).wrapping_add(1256u64)) as u64;
                r[11] =
                    (TABLE[((r[12] - 4360459496u64) / 4 + (r[11] as u32) as u64) as usize]) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[11] = (16034u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (27954u32 << 16)) as u64;
                r[12] = ((r[10] as u32).rotate_right(8)) as u64;
                r[8] = ((r[9] as u32)
                    .wrapping_mul((r[11] as u32))
                    .wrapping_add((r[8] as u32))) as u64;
                r[11] = (4294944766u32) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = (21563u32) as u64;
                r[12] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[8] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                r[10] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[11] = (19459u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (50791u32 << 16)) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[11] as u32))) as u64;
                r[2] = ((r[9] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[9] = ((r[8] as u32).rotate_right(23)) as u64;
                r[3] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = (4303u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (26937u32 << 16)) as u64;
                r[9] = ((r[2] as u32).wrapping_add((r[9] as u32))) as u64;
                r[4] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                block = if ((r[2] as u32) & (1 << 18)) == 0 {
                    0x102f40978
                } else {
                    0x102f408e4
                };
                continue;
            }
            0x102f408e4 => {
                r[8] = ((r[4] as u32) ^ (r[2] as u32)) as u64;
                r[9] = ((r[3] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(510u32)) as u64;
                r[10] = (4360458240u64) as u64;
                r[10] = ((r[10]).wrapping_add(1256u64)) as u64;
                r[9] =
                    (TABLE[((r[10] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[11] = ((r[8] as u32).rotate_right(11)) as u64;
                r[9] = ((r[1] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[12] = ((r[9] as u32).rotate_right(19)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[3] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[8] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                r[12] = ((r[11] as u32).rotate_right(15)) as u64;
                r[13] = ((r[8] as u32).rotate_right(20)) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32) ^ (r[8] as u32).rotate_right(5)) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(6u32)) as u64;
                r[12] =
                    (TABLE[((r[10] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[8] as u32).rotate_right(25)) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[12] = ((r[9] as u32) & 255u32) as u64;
                r[12] = ((r[12] as u32).wrapping_add(210u32)) as u64;
                r[12] =
                    (TABLE[((r[10] - 4360459496u64) / 4 + (r[12] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32).wrapping_add((r[12] as u32))) as u64;
                r[1] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[9] = ((r[8] as u32) & 255u32) as u64;
                r[9] = ((r[9] as u32).wrapping_add(433u32)) as u64;
                r[9] =
                    (TABLE[((r[10] - 4360459496u64) / 4 + (r[9] as u32) as u64) as usize]) as u64;
                r[3] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = (42502u32) as u64;
                r[9] = (((r[9] as u32) & 65535u32) | (49990u32 << 16)) as u64;
                r[9] = ((r[1] as u32).wrapping_mul((r[9] as u32))) as u64;
                r[4] = ((r[9] as u32) ^ (r[8] as u32)) as u64;
                block = 0x102f40978;
            }
            0x102f40978 => {
                r[8] = ((r[1] as u32) ^ (r[2] as u32)) as u64;
                block = 0x102f4097c;
            }
            0x102f4097c => {
                r[9] = ((r[4] as u32) ^ (r[3] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f40984 => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = (15900u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (33911u32 << 16)) as u64;
                r[12] = ((r[12] as u32).wrapping_add((r[13] as u32))) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(91u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[13] as u32) ^ (r[11] as u32)) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                block = 0x102f409c0;
            }
            0x102f409c0 => {
                r[10] = ((r[10] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(55u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[9] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[9] as u32) & 255u32) as u64;
                r[10] = ((r[10] as u32).wrapping_add(143u32)) as u64;
                r[10] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[10] as u32) as u64) as usize]) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[9] as u32) ^ (r[13] as u32)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (40471u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (11120u32 << 16)) as u64;
                r[11] = ((r[10] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[9] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[10] as u32) ^ (r[11] as u32)) as u64;
                r[13] = (23651u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (18733u32 << 16)) as u64;
                r[13] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = ((r[12] as u32).rotate_right(30)) as u64;
                r[15] = ((r[11] as u32).rotate_right(12)) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[14] as u32))) as u64;
                r[14] = ((r[13] as u32).rotate_right(26)) as u64;
                r[14] = ((r[15] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[14] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[11] = (30558u32) as u64;
                r[11] = (((r[11] as u32) & 65535u32) | (55967u32 << 16)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(264u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[8] = ((r[10] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[10] = ((r[9] as u32) ^ (r[11] as u32)) as u64;
                r[11] = ((r[9] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[8] as u32))) as u64;
                r[13] = ((r[10] as u32) ^ (r[8] as u32)) as u64;
                r[8] = ((r[8] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[9] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[11] as u32) ^ (r[12] as u32)) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f40c08;
                continue;
            }
            0x102f40a84 => {
                r[12] = ((r[9] as u32) ^ (r[12] as u32)) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(245u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[10] as u32) ^ (r[12] as u32)) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[13] = ((r[12] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(174u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (32509u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (7920u32 << 16)) as u64;
                r[12] = ((r[10] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[13] = (59660u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (1954u32 << 16)) as u64;
                r[10] = ((r[11] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[10] as u32))) as u64;
                r[11] = ((r[12] as u32).wrapping_add((r[11] as u32))) as u64;
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[12] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[11] as u32) ^ (r[10] as u32)) as u64;
                r[11] = ((r[11] as u32) ^ (r[12] as u32).rotate_right(31)) as u64;
                r[13] = ((r[10] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(351u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                block = if ((r[10] as u32) & (1 << 19)) == 0 {
                    0x102f3e33c
                } else {
                    0x102f40b04
                };
                continue;
            }
            0x102f40b04 => {
                r[12] = ((r[12] as u32) ^ (r[10] as u32)) as u64;
                r[9] = ((r[11] as u32).wrapping_add((r[9] as u32))) as u64;
                r[9] = ((r[9] as u32).wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(306u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[13] as u32))) as u64;
                r[13] = ((r[11] as u32) & 255u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add(250u32)) as u64;
                r[13] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[13] as u32) as u64) as usize]) as u64;
                r[9] = ((r[13] as u32).wrapping_add((r[9] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[9] as u32))) as u64;
                r[13] = (2403u32) as u64;
                r[13] = (((r[13] as u32) & 65535u32) | (42262u32 << 16)) as u64;
                r[14] = ((r[11] as u32).rotate_right(18)) as u64;
                r[12] = ((r[9] as u32)
                    .wrapping_mul((r[13] as u32))
                    .wrapping_add((r[12] as u32))) as u64;
                r[13] = ((r[12] as u32).rotate_right(24)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[9] = ((r[13] as u32) ^ (r[9] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[9] as u32).rotate_right(24)) as u64;
                r[14] = ((r[11] as u32).rotate_right(28)) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[13] as u32) ^ (r[12] as u32)) as u64;
                block = if ((r[9] as u32) & (1 << 12)) == 0 {
                    0x102f40c00
                } else {
                    0x102f40b70
                };
                continue;
            }
            0x102f40b70 => {
                r[12] = ((r[12] as u32) ^ (r[9] as u32)) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[13] = ((r[11] as u32).wrapping_sub((r[12] as u32))) as u64;
                r[14] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[13] = ((r[13] as u32).rotate_right(30)) as u64;
                r[15] = (15481u32) as u64;
                r[13] = ((r[13] as u32).wrapping_add((r[15] as u32))) as u64;
                r[15] = (4294958621u32) as u64;
                r[14] = ((r[14] as u32).wrapping_add((r[15] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[11] = ((r[11] as u32).wrapping_sub((r[10] as u32))) as u64;
                r[12] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_sub((r[11] as u32))) as u64;
                r[14] = ((r[12] as u32).rotate_right(3)) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[13] as u32))) as u64;
                r[13] = (29434u32) as u64;
                r[13] = ((r[14] as u32).wrapping_add((r[13] as u32))) as u64;
                r[14] = (9384u32) as u64;
                r[14] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[13] = ((r[13] as u32) ^ (r[14] as u32)) as u64;
                r[11] = ((r[13] as u32).wrapping_add((r[11] as u32))) as u64;
                r[13] = ((r[10] as u32).rotate_right(24)) as u64;
                r[14] = ((r[11] as u32).rotate_right(27)) as u64;
                r[15] = ((r[11] as u32) & 255u32) as u64;
                r[15] = ((r[15] as u32).wrapping_add(94u32)) as u64;
                r[8] =
                    (TABLE[((r[8] - 4360459496u64) / 4 + (r[15] as u32) as u64) as usize]) as u64;
                r[8] = ((r[8] as u32) ^ (r[10] as u32)) as u64;
                r[10] = ((r[13] as u32).wrapping_add((r[12] as u32))) as u64;
                r[10] = ((r[10] as u32).wrapping_add((r[14] as u32))) as u64;
                r[12] = ((r[10] as u32).wrapping_add((r[8] as u32))) as u64;
                r[11] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                r[10] = ((r[11] as u32).wrapping_add((r[8] as u32))) as u64;
                r[8] = ((r[11] as u32).wrapping_add((r[12] as u32))) as u64;
                r[11] = ((r[8] as u32).wrapping_add((r[10] as u32))) as u64;
                r[12] = ((r[12] as u32).wrapping_sub((r[10] as u32))) as u64;
                block = 0x102f40c00;
            }
            0x102f40c00 => {
                r[8] = ((r[10] as u32) ^ (r[9] as u32)) as u64;
                block = 0x102f40c04;
            }
            0x102f40c04 => {
                r[9] = ((r[12] as u32) ^ (r[11] as u32)) as u64;
                block = 0x102f40c08;
            }
            0x102f40c08 => {
                r[0] = ((r[9] as u32).wrapping_add((r[8] as u32))) as u64;
                return r[0] as u32;
            }
            _ => unreachable!("invalid PlayPlay block"),
        }
    }
}
const TABLE: [u32; 768] = [
    0xb5cf4cf0, 0x7ecd1756, 0x753158d7, 0xeeef9e6b, 0x287f7bc9, 0xaa149e66, 0xbbcf9095, 0xfd364afb,
    0x159bafe5, 0xb4c179d9, 0x182957a9, 0x48118ea5, 0xab796c75, 0xbd345ea3, 0x3ec98140, 0x2d56e5b8,
    0x6ebda01e, 0xe87be5b3, 0x49765cb4, 0xacde3a83, 0x49b5cae, 0x1d00c198, 0x56909ef6, 0xd825c193,
    0xe9e0b3c1, 0x37282f9, 0x7d30c88d, 0x6002abd, 0x463a7ad6, 0x7622b1d2, 0xd98a8fa1, 0x972c69e,
    0x2cac3c36, 0xa66a81cb, 0x9ccec34b, 0x168d08e0, 0x77877fe0, 0xdaef5db0, 0x32ac7fdb, 0x96145dab,
    0xa2cf06f0, 0x9e33915a, 0x17f1d6ee, 0x3183a625, 0x22565bbb, 0x34114dea, 0xadcf937e, 0xa433d4ff,
    0x79bb2ce, 0x3783e9ca, 0x5abd5f63, 0xd47ba4f8, 0xee0d742f, 0x93ddb0de, 0xa598a30d, 0x1f56e8a2,
    0x60bda308, 0x72789537, 0xf40db7d4, 0xcc44b486, 0x64303ee9, 0x5f94c952, 0x289293b9, 0x62227116,
    0xdbe0b6ab, 0xf57285e2, 0xe3ffea5a, 0x65950cf7, 0x9f24ea55, 0x20ba0cf2, 0x63873f25, 0xe51c61c2,
    0xd3a9c63a, 0x553ee8d7, 0x66f9db06, 0xa089b863, 0x221edb00, 0x33d9cd2f, 0x92416215, 0xd50e9448,
    0x6cfa1eaa, 0x90339443, 0xa1ee8672, 0x2383a90f, 0x5d13866d, 0x93a63024, 0xcd360d82, 0x4ecb301f,
    0x91986252, 0x2983ecb4, 0x24e8771e, 0x1375db95, 0x950afe32, 0xce9adb90, 0x502ffe2d, 0x61eaf05c,
    0xe38012f9, 0x64789820, 0x5adcd9a0, 0xbe44b770, 0xee2cee6c, 0x5194cc3c, 0x634fbe6a, 0xe4e4e108,
    0xd372457f, 0xc444fb15, 0xd5ffed44, 0xef91bc7b, 0x52f99a4a, 0xaab6bc76, 0xc31c215f, 0xfcabfebd,
    0x7e41215a, 0x8ffc1389, 0x58f9ddef, 0x9289bb4d, 0xac1b8a84, 0x2ac4262, 0x1c3e1199, 0x7fa5ef69,
    0x9160e197, 0x12f60434, 0x4c85e192, 0x8a52cadc, 0x4111070, 0x1da2dfa7, 0x9761253c, 0xd8c7dfa2,
    0x52862537, 0x48ea66b7, 0xac524487, 0xbe0d36b5, 0x46dc98e5, 0xc09ade7a, 0xda2cadb1, 0x53eaf345,
    0x4a4f34c6, 0xc40d7a5a, 0xdd9f4992, 0x41072761, 0xe02cf156, 0xdb917bbf, 0x39f910a6, 0x4bb402d4,
    0xc5724869, 0x6d902cf, 0x80974864, 0x9a29179b, 0x88b67c13, 0x51b44679, 0x4d18d0e3, 0xe5045b45,
    0x83dd0de, 0x81fc1672, 0x9b8de5a9, 0xf21e9d87, 0xbb06cbe, 0x45404a1c, 0xe3e1483, 0x1ff906b1,
    0xa18e294e, 0x79c52601, 0xf3836b96, 0x34ea25fc, 0xaea86b90, 0xc83a3ac8, 0xd9f52cf6, 0xa2f2f75d,
    0x91805bd5, 0x13157e72, 0x364ef40a, 0xce3a7e6d, 0xc99f08d6, 0x32ee634, 0x39c18feb, 0xbaba1512,
    0x3c4f37af, 0x4e0a29de, 0xcf9f4c7b, 0xe15a3eaa, 0x3fc1d390, 0x3b265dfa, 0x74b63b57, 0xf64b5df4,
    0x4f6ef7ec, 0xd1041a8a, 0xa93f7e7, 0x4126a19e, 0x7ab67efc, 0x761b0966, 0xf7b02c03, 0x96b1e32,
    0xb2d52bfe, 0xbf8c5f6, 0x6a605adc, 0x7c1b4d0b, 0xfdb06fa8, 0xf6b61d6, 0x50d21c3d, 0x7f8de8eb,
    0xa2c75e84, 0x245c8121, 0x7d801b19, 0xff153db6, 0x38a51b14, 0xba3a3db1, 0xa8c7a229, 0xc2597160,
    0x3c17b6f5, 0x377c415e, 0x284ef6f4, 0x58372df0, 0x98717e09, 0xaa2c7037, 0xc3be3f6f, 0x3d7c8503,
    0x7ee33f6a, 0xf8a184fe, 0xd0d881b1, 0x99d64c17, 0xc9be8314, 0x2d2660e3, 0x66b63e41, 0x80480d78,
    0xfa06530d, 0xf06a948d, 0x6a28da21, 0x83baa959, 0x44e196b7, 0x8648511d, 0xe9b02eec, 0xf66ad832,
    0xf1cf629b, 0x6b8da830, 0xacf46296, 0x26b2a82b, 0x40447762, 0x16b64c0, 0xf7cfa640, 0x98a986f,
    0xb2f4a63b, 0xc4af986a, 0x28177639, 0x41a94571, 0x9839fd4e, 0xf934744f, 0x72f2b9e3, 0xb459744a,
    0xc6146678, 0x47a98915, 0x3636ed8d, 0x999ecb5d, 0xdb0585c3, 0x54c3cb58, 0xb5be4258, 0x2f7c87ed,
    0x490e5724, 0x379bbb9c, 0xb930de39, 0xf2c0bb97, 0x7455de34, 0x8610d062, 0xe978ae32, 0x72481062,
    0x60d574d9, 0xe26a9776, 0xf42589a5, 0x75baac42, 0x87759e71, 0xe5dd3357, 0x1f6d10b5, 0xe86adb1b,
    0xe3cf6585, 0xf58a57b4, 0x771f7a51, 0xb0af57af, 0xe7420166, 0x20d1dec3, 0xa2670160, 0xb421f38f,
    0x3cf155bf, 0xa059338e, 0xb21425bd, 0x107bbaa3, 0x2236acd2, 0xa3cbcf6f, 0xb586c19e, 0x371be43b,
    0x25a948b3, 0xae78aae2, 0x11e088b2, 0x239b7ae0, 0xa5309d7e, 0xdec07adb, 0x60559d78, 0x4ee301f0,
    0xd078248d, 0xe23316bc, 0x6b0278ec, 0xe4c0be80, 0xfe528db7, 0x3e8cddd0, 0x5047cfff, 0xd1dcf29c,
    0xe397e4ca, 0x24fe9f31, 0xe6258c8f, 0xffb75bc6, 0x564813a4, 0x6fd9e2db, 0xe998286f, 0xcd19e08,
    0x8e66c0a5, 0xa021b2d4, 0x9685f454, 0x57ace1b2, 0x713eb0e9, 0x12d1e1ad, 0x2c63b0e4, 0xa621f679,
    0x7e58f32b, 0xffee15c9, 0x11a907f7, 0x69662a23, 0x1436afbb, 0x2dc87ef3, 0xa786c487, 0x9deb0608,
    0x17a94b9c, 0x59100602, 0x6acaf831, 0xce32d601, 0xfe1b0cfd, 0xa8eb9296, 0x9f4fd416, 0x190e19ab,
    0x5a74d411, 0xd43319a5, 0xedc4e8dd, 0xdc524d54, 0x3fba2b24, 0xc8898d54, 0x607517b6, 0x5bd9a21f,
    0xd597e7b4, 0xef29b6eb, 0x45ba6ec9, 0x5f4c3e00, 0x98dc1b5e, 0xfc43f92d, 0x7394d7f3, 0xf529fa90,
    0x2eb9d7ee, 0x471f3cd7, 0x8885f73e, 0x9a40e96c, 0x1bd60c09, 0x5565e967, 0x8bf8931e, 0xcf11845,
    0x8e863ae3, 0xa0412d11, 0x3a90ae1, 0x1d3ada18, 0x56cab776, 0x8d5d612d, 0xc6ed3e8b, 0x48826128,
    0xa1a5fb20, 0x233b1dbd, 0x5ccafb1b, 0xde601db8, 0xb6971a6a, 0xc8520c99, 0x49e72f36, 0x5ba22165,
    0x4c74d6fa, 0x5e2fc929, 0xbc975e0f, 0xce52503e, 0xc9b6daa8, 0x61a2650a, 0x84dbdaa2, 0x670fd40,
    0xf4fe61b7, 0xbdfc2c1e, 0xcfb71e4c, 0x514c40ea, 0x8adc1e47, 0x8640a8b1, 0xfafea55c, 0xf6632fc6,
    0x8e4eba28, 0x89b34492, 0x7a85fa27, 0x8c40ec56, 0xa5d2bb8d, 0xfc63736b, 0x15f542a2, 0x8fb38837,
    0xb2ecfdcf, 0x4ad88831, 0x463d129b, 0xf3add02, 0xfdc84179, 0x3f2efbe0, 0xb8ed4174, 0xd27f10ab,
    0x4c3d5640, 0x247452f3, 0xbc5fdd55, 0x1d5a5455, 0x80c23225, 0xba520f83, 0xd3e3deba, 0x4da2244e,
    0x440665cf, 0xbdc4ab63, 0xf75488c1, 0x78e9ab5e, 0xd9e4225f, 0xeb9f148d, 0x4f06f25d, 0x456b33dd,
    0xbf297972, 0x9033d8, 0x7a4e796d, 0x93e048a4, 0xea710082, 0x4b6b7782, 0x84fb54e0, 0xe86332af,
    0x184b69ac, 0x7bb3477b, 0xd37069a6, 0xebd5ce90, 0x2d3c88f6, 0xee637654, 0x7f5458b, 0x19b037ba,
    0x9b455a57, 0xd4d537b5, 0xed3a9c9f, 0x44f7beca, 0xa85f9c99, 0xc1f16bd1, 0x42e9f0f8, 0xc47f1395,
    0xb30c780d, 0x34a19aaa, 0x465c8cd8, 0xa9c46aa8, 0xd9aca1a4, 0x3d147f74, 0x3378c0f4, 0xb471461b,
    0x360668b8, 0x47c15ae7, 0xc9567d84, 0x2e65ae2, 0x664e38b1, 0x7308e1f7, 0xd670bfc6, 0x658f6c2,
    0x70fb1425, 0xf29036c2, 0x44b28f0, 0x62b2bdd6, 0x746db005, 0xf602d2a2, 0x7bdc4d1, 0x414da22f,
    0xa4b6c95, 0x5aff6ff, 0x64178be5, 0x75d27e14, 0xf767a0b1, 0x30f77e0f, 0xb28ca0ac, 0xc44792da,
    0xb2d4f752, 0x7bd2c1b9, 0x9f0c3751, 0x20a159ee, 0x325c4c1d, 0xb3f16eba, 0xa27ed332, 0xb439c561,
    0x35cee7fe, 0x6f5ec55b, 0x385c8fc2, 0x33c11a2c, 0xcbaca48e, 0xa3e3a140, 0x2578c3de, 0x5f08a13b,
    0x789a7073, 0xf258b607, 0xe0e61a7f, 0xa9e3e4e5, 0xa5486f4f, 0x3d33f9b1, 0x606d6f4a, 0xf858f9ac,
    0xf3bd8416, 0xea21c596, 0x63e00b2a, 0xecaf6d5a, 0x666db2ef, 0x7fff8226, 0xf9bdc7ba, 0x1cf73d53,
    0x1dcfb69, 0x8d19c468, 0xbd01fb64, 0x2069d934, 0x81645034, 0xfb2295c9, 0xf186d749, 0x6b451cde,
    0x8e7e9277, 0xbe66c973, 0x21cea742, 0x798bc96e, 0x91f12e57, 0x1ac09087, 0x947ed61b, 0xae10a553,
    0x27ceeae7, 0x4160ba1e, 0x7af0977c, 0x9355fc66, 0xeb131e91, 0x4e7afc61, 0xaf757361, 0x2933b8f6,
    0x6a9a735c, 0x5927d7d4, 0xdabcfa71, 0xec77eca0, 0x66363234, 0x7fc8016b, 0x709ab701, 0x8255a930,
    0xc28ff948, 0xdc21c87f, 0xeddcbaae, 0x6f71dd4b, 0xa901baa9, 0x22c0003e, 0x192441be, 0xe2220c24,
    0xf3dcfe53, 0x5744dc23, 0xaf01fe4e, 0xaa6688b8, 0x8ce1d9e, 0x1a890fcc, 0x9c1e3269, 0xadd92498,
    0x9eabda2e, 0xb066cc5c, 0xabcb56c6, 0x20895371, 0x1beddddb, 0x9d830078, 0xd712ddd6, 0x58a80073,
    0x6a62f2a2, 0x10332f51, 0x21ee2180, 0x45279719, 0xdd13217b, 0xd877abe4, 0x70633646, 0x489a32f9,
    0xca2f5596, 0x2352ef8e, 0x64b9a9f5, 0xde77ef89, 0xf032e1b8, 0x71c80455, 0x49ff0108, 0xe1ea8b6a,
    0x5240103, 0x9d0f8b65, 0xdfdcbd98, 0xf96e8ccf, 0x4fff44ad, 0x61ba36db, 0xb2444a7, 0x1cdf36d6,
    0x9e745973, 0x99d8e3dd, 0xe96e088, 0x516412bb, 0x92cacd21, 0xc8912b6, 0x261ae1ed, 0x9fd92782,
    0xd96904df, 0xffbae97, 0x3335242f, 0xaa8602f5, 0xdede0c4, 0x3dd617c1, 0xa13df590, 0x97a23711,
    0x11607ca5, 0x4af05a03, 0xcc857ca0, 0xde406ecf, 0x670fd0fe, 0xca77aece, 0xd7325813, 0x3a9a35e3,
    0x542c051a, 0xcdea4aae, 0xdfa53cdd, 0x890f4aa9, 0x779caf21, 0xd8972622, 0x3bff03f1, 0x6be73aed,
    0xcf4f18bd, 0x270c3ae8, 0x3f719fd2, 0x80d85a38, 0x92934c67, 0xc5191fb, 0x9520f42b, 0xf888d1fb,
    0x287108f7, 0x68ab590f, 0x9893900c, 0xfbfb6ddb, 0x2be3a4d7, 0x4f1d1a70, 0x181ae4d7, 0x6a8494e,
    0x883d6bec, 0x99f85e1a, 0xfd603bea, 0x551d5e15, 0xb8853be5, 0xc53fe52a, 0xc0a46f94, 0x89a239fa,
    0xc3321758, 0x44c739f5, 0x56822c24, 0xd04071b8, 0xc6a4b338, 0xc2093da2, 0x59f4c804, 0x7d2e3d9d,
    0x462c0803, 0x57e6fa32, 0xb64e8f18, 0xc8098147, 0x41c7c6db, 0x832e8142, 0x94e97370, 0x167e960e,
    0xeeb592c0, 0xb7b35d27, 0xc96e4f55, 0x72d85d22, 0x84934f50, 0x62871ed, 0x17e3641c, 0x670c894,
    0x8805eb31, 0xf2a80893, 0x8a9392f5, 0x85f81d5f, 0x78d3ffc, 0xf61aa474, 0x2faa81d1, 0xb13fa46f,
    0xc2fa969d, 0x448fb93a, 0x875ceb6d, 0x1f4875cf, 0xf77f7282, 0x7914951f, 0xb2a4727d, 0xc45f64ac,
    0x45f48749, 0x7f8464a7, 0xb6170e5e, 0x20b92bc0, 0xb8a4b622, 0xb409408c, 0xe3f17788, 0x47595557,
    0x5413fe9d, 0xdf50c79b, 0xf10bb9ca, 0x72a0dc67, 0xcbc4765f, 0x4d5998fc, 0x86e9765a, 0x7d4db7da,
    0xe0b595aa, 0x109dcca6, 0x7405aa76, 0xad9587d3, 0x7693523a, 0x90252171, 0xe6b5d94f, 0xf870cb7d,
    0x12029ab5, 0x756a7884, 0xcd279aaf, 0xe58cff99, 0x1f1cdcf7, 0xe81aa75d, 0x1ac7694, 0x3b3c53f2,
    0xb4fa9987, 0xce8c68be, 0xec6b8d7, 0x3eaeefd3, 0xa216cda2, 0xd1ff049f, 0xa4a47567, 0xbe36449e,
    0xacc3a916, 0x2681eeaa, 0x4013bde1, 0xb9d20376, 0xfb38bddc, 0x74f70371, 0x6b5b44f1, 0x162bca8a,
    0x46140186, 0x694d771f, 0xeae299bc, 0xfc9d8beb, 0x765bd17f, 0x6cc01300, 0xe67e5894, 0x4778cf95,
    0x6ab2452e, 0x29dcf90, 0xfe0259f9, 0x5c69eedf, 0x6e24e10e, 0xe7e326a3, 0x2949e109, 0xa308269e,
    0x4029d9e, 0x3d927afc, 0x742524b3, 0x975e9a4c, 0x2f4a24ae, 0x2aaeaf18, 0xa46cf4ac, 0xbdfec3e3,
    0x148f7bc1, 0x7589f2c2, 0xaf19d01f, 0x30aef2bc, 0x2c137d26, 0xc3ff0788, 0x9c36043b, 0x1dcb26d8,
];

#[cfg(test)]
mod tests {
    use super::*;
    use data_encoding::HEXLOWER;

    #[test]
    fn matches_spotify_874() {
        let vectors = [
            (
                "0000000000000000000000000000000000000000",
                "00000000000000000000000000000000",
                "6a9987e23854ca6eaca1bf101a13b980",
            ),
            (
                "ffffffffffffffffffffffffffffffffffffffff",
                "ffffffffffffffffffffffffffffffff",
                "ce1d53f12fd12b31eb492dbc21274196",
            ),
            (
                "000102030405060708090a0b0c0d0e0f10111213",
                "000102030405060708090a0b0c0d0e0f",
                "9fc7e2c5921a952b01e14e851eeb4633",
            ),
            (
                "b11af584587b342b769a975a4286875daeec9905",
                "fc2cd514445d132354f35f61775a5b16",
                "5f3e0d4c73533853dee96283f713c38e",
            ),
            (
                "5455409815047b541fb17c02c666d4810f09981a",
                "cbfa3a3048d892f9c7774c667a9bc192",
                "a8bfa880fe32db2cec19e02c8a87088b",
            ),
            (
                "fdef8c19d7e84945db24447e00e30ca7705ea704",
                "aadec987012006ab7630f2ff2a030319",
                "64790d63bf7b09163df0a22593ea31ad",
            ),
            (
                "86bcf11ecb198607c15a58515db43cf4292c5ea9",
                "60370fe1bc33f0851dd48419129bad35",
                "a630d1940782333c2f5e725226629fb8",
            ),
            (
                "f576ced5b9f8255ce652a8994f26e1048371f1bb",
                "1361ff4e24839c86de5154d6eab9e3f3",
                "1c0bc0198a67103a709b28147e880006",
            ),
            (
                "ae26684a2dad7be9196ad9268b3b7e2df8a72847",
                "27d5e8af437e5c428bd1f34dfc792e32",
                "a951c43a74d3c142d3d4faa353b89ac3",
            ),
            (
                "eead3eff6ff6729d204d004036802ae7bd6d6450",
                "492e92a14fb68d5d366f6de254adffef",
                "7b802a7fab932b26578158bdebd1b8cb",
            ),
            (
                "c113de4ca1d19005279fa1ce8f759443411e81a5",
                "7699c16b4c793737490e288f567b9bee",
                "944ad1fcbea15a7664de7df46a8d8068",
            ),
            (
                "2d9f97d8bf7656fdb343d6b18fd9d672b2099981",
                "fb98f51dcb795f4d029da43fa75534f8",
                "938be5ebe6c9f416fd96b20a2cb1633b",
            ),
            (
                "ab3dc4c86c988876bd5820e2d06b557b61894e67",
                "e28f6ec38e7a1d1d5fbb7e1d6e0eae4b",
                "2967484e1d77ac851634e62addccca2e",
            ),
            (
                "53077b620dbe46e536272472e8846f3e023d8ad9",
                "7c49de248d806c5c03b947bef6092c71",
                "70de7b06b8f505f0400ca3c54511c843",
            ),
            (
                "7a5754c78c2abbe844c53c75afc6848bfdd83d6e",
                "57e4a52d0fad5919298b2f73c9901933",
                "f44b4fa8d6e2c6375762adca1c9588fb",
            ),
            (
                "af5902eb975361e66e82ca618b818fd0d76cb60d",
                "5964a3fc329c5a410b9b8e0e4420c47a",
                "029ab61e11261e4d16b11c48c75bd462",
            ),
        ];
        for (file, key, expected) in vectors {
            let file: [u8; 20] = HEXLOWER
                .decode(file.as_bytes())
                .unwrap()
                .try_into()
                .unwrap();
            let key: [u8; 16] = HEXLOWER.decode(key.as_bytes()).unwrap().try_into().unwrap();
            assert_eq!(HEXLOWER.encode(&deobfuscate(&key, &file)), expected);
        }
    }
}
