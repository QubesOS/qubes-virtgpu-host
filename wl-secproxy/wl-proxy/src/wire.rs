use crate::{trans::MessageFormatter, utils::bytes::as_bytes_mut};

impl MessageFormatter<'_> {
    #[inline(always)]
    pub(crate) fn words<const N: usize>(&mut self, words: [u32; N]) {
        self.buffer[self.words_written..][..words.len()].copy_from_slice(&words);
        self.words_written += words.len();
    }

    #[inline(always)]
    pub(crate) fn array(&mut self, data: &[u8]) {
        self.words([data.len() as u32]);
        as_bytes_mut(&mut self.buffer[self.words_written..])[..data.len()]
            .copy_from_slice(data);
        self.words_written += (data.len() + 3) / 4;
    }

    #[inline(always)]
    pub(crate) fn string(&mut self, data: &str) {
        let len = data.len() + 1;
        self.words([len as u32]);
        let tail = as_bytes_mut(&mut self.buffer[self.words_written..]);
        tail[..data.len()].copy_from_slice(data.as_bytes());
        tail[data.len()] = 0;
        self.words_written += (len + 3) / 4;
    }
}
