//! Trivium (eSTREAM 하드웨어 포트폴리오, 학습용)
//! 288비트 상태 s1..s288 을 bool 배열 s[0..288]로 둔다.

pub struct Trivium {
    s: [u8; 288],
}

impl Trivium {
    /// key, iv 는 80비트. 비트 i 는 바이트 i/8 의 i%8 번째
    /// 비트(LSB 먼저)로 읽는다.
    pub fn new(key: &[u8; 10], iv: &[u8; 10]) -> Self {
        let mut s = [0u8; 288];
        for i in 0..80 {
            s[i] = (key[i / 8] >> (i % 8)) & 1;
            s[93 + i] = (iv[i / 8] >> (i % 8)) & 1;
        }
        s[285] = 1;
        s[286] = 1;
        s[287] = 1;
        let mut t = Trivium { s };
        for _ in 0..4 * 288 {
            t.round();
        }
        t
    }

    fn round(&mut self) -> u8 {
        let s = &self.s;
        let mut t1 = s[65] ^ s[92];
        let mut t2 = s[161] ^ s[176];
        let mut t3 = s[242] ^ s[287];
        let z = t1 ^ t2 ^ t3;
        t1 ^= (s[90] & s[91]) ^ s[170];
        t2 ^= (s[174] & s[175]) ^ s[263];
        t3 ^= (s[285] & s[286]) ^ s[68];
        let s = &mut self.s;
        s.copy_within(177..287, 178);
        s[177] = t2;
        s.copy_within(93..176, 94);
        s[93] = t1;
        s.copy_within(0..92, 1);
        s[0] = t3;
        z
    }

    pub fn bit(&mut self) -> u8 {
        self.round()
    }

    pub fn apply(&mut self, data: &mut [u8]) {
        for b in data.iter_mut() {
            let mut k = 0u8;
            for i in 0..8 {
                k |= self.bit() << i;
            }
            *b ^= k;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_balance() {
        let key = [7u8; 10];
        let iv = [9u8; 10];
        let mut m = *b"attack at dawn, attack at dawn!!";
        Trivium::new(&key, &iv).apply(&mut m);
        assert_ne!(&m, b"attack at dawn, attack at dawn!!");
        Trivium::new(&key, &iv).apply(&mut m);
        assert_eq!(&m, b"attack at dawn, attack at dawn!!");
        let mut t = Trivium::new(&key, &iv);
        let ones: u32 = (0..20000).map(|_| t.bit() as u32).sum();
        assert!((9500..10500).contains(&ones));
    }

    #[test]
    fn iv_changes_stream() {
        let mut a = [0u8; 16];
        let mut b = [0u8; 16];
        Trivium::new(&[0; 10], &[0; 10]).apply(&mut a);
        let mut iv = [0u8; 10];
        iv[0] = 1;
        Trivium::new(&[0; 10], &iv).apply(&mut b);
        let diff: u32 =
            a.iter().zip(&b).map(|(x, y)| (x ^ y).count_ones()).sum();
        assert!(diff > 40 && diff < 88);
    }
}
