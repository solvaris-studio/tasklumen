//! The value with which Windows remembers whether an entry that starts by itself counts. The entry
//! stays where it is, so Windows Task Manager and the Settings show the same and can change it back.
//! Microsoft does not document the format.

/// A flag in the first byte.
const DISABLED: u8 = 1;
/// The first bytes of a new value. Windows writes the same.
const NEW: [u8; 4] = [2, 0, 0, 0];

/// The value is not one that we know, so nobody may change it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnknownSwitch;

/// What has to be written to switch an entry on or off, or `None` if it is so already. `value` is
/// what is there, and `now` is the time as Windows counts: it remembers since when an entry is off.
pub fn switched(
    value: Option<&[u8]>,
    enabled: bool,
    now: u64,
) -> Result<Option<[u8; 12]>, UnknownSwitch> {
    let [flags, rest @ ..] = match value {
        Some(bytes) => {
            let bytes: [u8; 12] = bytes.try_into().map_err(|_| UnknownSwitch)?;
            let [head @ .., _, _, _, _, _, _, _, _] = bytes;
            head
        }
        None => NEW,
    };
    if enabled == (flags & DISABLED == 0) {
        return Ok(None);
    }
    let since = if enabled { 0 } else { now };
    let mut bytes = [0; 12];
    bytes[0] = flags ^ DISABLED;
    bytes[1..4].copy_from_slice(&rest);
    bytes[4..].copy_from_slice(&since.to_le_bytes());
    Ok(Some(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_goes_off_and_on_and_keeps_what_windows_has_written() {
        let off = [3, 0, 0, 0, 9, 1, 0, 0, 0, 0, 0, 0];
        assert_eq!(switched(None, true, 265), Ok(None));
        assert_eq!(switched(None, false, 265), Ok(Some(off)));
        assert_eq!(switched(Some(&off), false, 300), Ok(None));
        let on = [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(switched(Some(&off), true, 300), Ok(Some(on)));
        let other = [7, 0, 9, 0, 5, 5, 5, 5, 5, 5, 5, 5];
        let on = [6, 0, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(switched(Some(&other), true, 300), Ok(Some(on)));
    }

    #[test]
    fn what_is_not_understood_is_not_changed() {
        for foreign in [&[][..], &[2; 11], &[2; 13]] {
            assert_eq!(switched(Some(foreign), false, 1), Err(UnknownSwitch));
            assert_eq!(switched(Some(foreign), true, 1), Err(UnknownSwitch));
        }
    }
}
