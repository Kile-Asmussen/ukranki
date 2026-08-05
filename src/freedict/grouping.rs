use super::schema::Entry;

/// Values seen in `partOfSpeech` that aren't actually a part of speech --
/// filtered out entirely before grouping (per SPEC.md's original "discard
/// Letter sections" rule, still applicable against this source; see
/// NOTES/NOTE-FORMAT-SKETCH.md open question 4). Only "character" observed
/// so far.
const NON_PART_OF_SPEECH: &[&str] = &["character"];

fn is_real_part_of_speech(entry: &Entry) -> bool {
    !NON_PART_OF_SPEECH.contains(&entry.part_of_speech.as_str())
}

/// One part-of-speech group: its name, and every entry sharing it, in
/// original response order.
pub struct PartOfSpeechGroup<'a> {
    pub part_of_speech: &'a str,
    pub entries: Vec<&'a Entry>,
}

/// Groups `entries` by `part_of_speech`, dropping non-part-of-speech
/// entries (e.g. "character"). Groups are ordered by each group's first
/// entry's position in `entries` (i.e. first-seen order), and entries
/// within a group keep their relative response order.
pub fn group_by_part_of_speech(entries: &[Entry]) -> Vec<PartOfSpeechGroup<'_>> {
    let mut groups: Vec<PartOfSpeechGroup<'_>> = Vec::new();

    for entry in entries.iter().filter(|e| is_real_part_of_speech(e)) {
        match groups.iter_mut().find(|g| g.part_of_speech == entry.part_of_speech) {
            Some(group) => group.entries.push(entry),
            None => groups.push(PartOfSpeechGroup {
                part_of_speech: &entry.part_of_speech,
                entries: vec![entry],
            }),
        }
    }

    groups
}
