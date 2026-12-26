//! Read-only v1 text projections. Hosts may narrow them with retain or clear.
//! New text can only be produced by recording a diagnostic.
use serde::Serialize;

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct Messages(pub(super) Vec<String>);

impl Messages {
    pub fn retain(&mut self, keep: impl FnMut(&String) -> bool) {
        self.0.retain(keep);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}

impl std::ops::Deref for Messages {
    type Target = [String];
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl IntoIterator for Messages {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a> IntoIterator for &'a Messages {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<T, const N: usize> PartialEq<[T; N]> for Messages
where
    String: PartialEq<T>,
{
    fn eq(&self, other: &[T; N]) -> bool {
        self.0 == other.as_slice()
    }
}
