import { SlowButton, SpeakButton } from "../components/ui";
import { Inline, Text } from "../design";
import { Options, PictureCard, pickedAnswer } from "./shared";
import { defineExercise } from "./types";

/*
 * A new word, met as a guess: its picture and four Spanish words, or the
 * word and four meanings. Nothing gives it away before the answer — no
 * sound, no meaning, no part of speech. The verdict shows the word, its
 * meaning and what kind of word it is, and the session says it. Not
 * scored: the word's own card comes later in the lesson.
 */

// Spec: DRILL-1, LRN-4
export const guess = defineExercise({
  kinds: ["guess"],
  ...pickedAnswer,
  unscored: true,
  revealsItself: true,
  render: (props) => {
    const { exercise } = props;
    const pictured = exercise.image != null;
    return (
      <>
        <Text variant="eyebrow">{pictured ? "New word · what is this?" : "New word · what does it mean?"}</Text>
        <div className="prompt-card">
          {pictured ? (
            <PictureCard exercise={exercise} />
          ) : (
            <Text variant="display" selectable>
              {exercise.pl}
            </Text>
          )}
        </div>
        <Options {...props} />
      </>
    );
  },
  verdictNote: (exercise) => (
    <div className="guess-reveal">
      <div className="guess-reveal__text">
        <Text variant="title" weight="bold" selectable>
          {exercise.pl}
        </Text>
        <Text tone="dim" selectable>
          {exercise.meaning}
        </Text>
        <Text variant="caption" tone="faint">
          {exercise.hint}
        </Text>
      </div>
      <Inline gap={2}>
        <SpeakButton text={exercise.pl} variant="tinted" />
        <SlowButton text={exercise.pl} variant="tinted" />
      </Inline>
    </div>
  ),
});
