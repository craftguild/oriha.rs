use crate::types::KindCount;

pub(crate) fn increment_kind_count(counts: &mut Vec<KindCount>, kind: &str, count: u32) {
    if count == 0 {
        return;
    }

    if let Some(entry) = counts.iter_mut().find(|entry| entry.kind == kind) {
        entry.count += count;
    } else {
        counts.push(KindCount {
            kind: kind.to_string(),
            count,
        });
    }
}
