//! Requests on their way from the game to the sequencer.

/// What each of the last turns asked the four lines of the sequencer for. Turns
/// and sound have clocks of their own, so up to sixteen turns may wait.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Requests {
    entries: [[u8; 4]; 16],
    current: [u8; 4],
    position: u8,
    count: u8,
    total_writes: u8,
}

impl Requests {
    pub fn write(&mut self, line: usize, value: u8) {
        self.current[line & 3] = value;
    }

    pub fn push(&mut self) {
        self.entries[usize::from(self.position & 0x0f)] = self.current;
        self.position = self.position.wrapping_add(1);
        if self.count < 16 {
            self.count += 1;
        }
        self.total_writes = self.total_writes.wrapping_add(1);
    }

    pub fn pop_into(&mut self, input_ports: &mut [u8; 4]) {
        if self.count != 0 {
            let index = self.position.wrapping_sub(self.count) & 0x0f;
            *input_ports = self.entries[usize::from(index)];
            self.count -= 1;
        }
    }

    pub fn discard_unused_frames(&mut self, input_ports: &[u8; 4]) {
        if self.count != 0 {
            let index = self.position.wrapping_sub(self.count) & 0x0f;
            if input_ports == &self.entries[usize::from(index)] {
                if self.total_writes >= 16 {
                    self.total_writes = 14;
                    self.count -= 1;
                }
                return;
            }
        }
        self.total_writes = 0;
    }

    pub fn reset(&mut self) {
        self.position = 0;
        self.count = 0;
        self.total_writes = 0;
    }

    #[must_use]
    pub fn current(&self) -> [u8; 4] {
        self.current
    }

    #[must_use]
    pub fn queued(&self) -> u8 {
        self.count
    }

    /// Bytes of [`Self::to_bytes`].
    pub const LENGTH: usize = 71;

    #[must_use]
    pub fn to_bytes(&self) -> [u8; Self::LENGTH] {
        let mut bytes = [0; Self::LENGTH];
        bytes[..4].copy_from_slice(&self.current);
        bytes[4..68].copy_from_slice(self.entries.as_flattened());
        bytes[68..].copy_from_slice(&[self.position, self.count, self.total_writes]);
        bytes
    }

    #[must_use]
    pub fn from_bytes(bytes: &[u8; Self::LENGTH]) -> Self {
        let (current, rest) = bytes.split_first_chunk().expect("four lines");
        let entries = &rest.as_chunks().0[..16];
        Self {
            entries: entries.try_into().expect("sixteen turns"),
            current: *current,
            position: bytes[68],
            count: bytes[69].min(16),
            total_writes: bytes[70],
        }
    }

    /// The queue and what the sequencer was last asked for, as C has them.
    #[cfg(feature = "layout")]
    #[must_use]
    pub fn oracle_snapshot(&self, input_ports: &[u8; 4]) -> [u8; 75] {
        let mut snapshot = [0; 75];
        snapshot[..Self::LENGTH].copy_from_slice(&self.to_bytes());
        snapshot[71..].copy_from_slice(input_ports);
        snapshot
    }
}
