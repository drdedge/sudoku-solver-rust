//! Cell-major front end (stub).
use super::front::Reg;
use super::ApexWith;

pub(crate) unsafe fn solve<R: Reg, const NR: usize>(_a: &mut ApexWith<R, NR>, _p: &[u8; 81], _limit: u32, _sol: &mut [u8; 81]) -> u32 {
    unimplemented!()
}
