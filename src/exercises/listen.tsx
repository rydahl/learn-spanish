import { DictationDiff, ListenButtons, useSayOnce } from "../components/Listen";
import { SentenceTiles } from "../components/SentenceTiles";
import { ListenCard, PairChoices, PairVerdictNote } from "../components/SoundPairCard";
import { Text } from "../design";
import { pickedAnswer, TypedField, typedAnswer } from "./shared";
import { defineExercise, type ExerciseProps } from "./types";
import { builtSentence } from "./wordOrder";

/*
 * The ear: write down a sentence as it is said (dictation), and tell two
 * words apart that differ by one sound (sound pairs).
 */

/** Dictation: heard, not seen, until it is checked; then word by word. */
function Dictation(props: ExerciseProps & { eyebrow?: string }) {
  const { exercise, isChecked, diff, eyebrow = "Write what you hear" } = props;
  // A dialogue line is said in its speaker's voice.
  const line = exercise.context[0];
  const gender = line?.gender ?? "";
  useSayOnce(exercise.pl, gender, exercise.key);
  return (
    <>
      <Text variant="eyebrow">{eyebrow}</Text>
      <div className="prompt-card listen-card">
        {line ? (
          <Text variant="caption" tone="faint">
            {line.speaker} says
          </Text>
        ) : null}
        <ListenButtons text={exercise.pl} gender={gender} />
      </div>
      {isChecked && diff.length > 0 ? <DictationDiff words={diff} /> : <TypedField {...props} />}
    </>
  );
}

export const dictation = defineExercise({
  kinds: ["dictation"],
  typed: true,
  // The sentence and its meaning, under the comparison, even when right.
  revealOnRight: true,
  ...typedAnswer,
  render: (props) => <Dictation {...props} />,
});

/** A word, heard and not seen, typed: checked like a typed word (one letter off is almost). */
export const wordDictation = defineExercise({
  kinds: ["wordDictation"],
  typed: true,
  revealOnRight: true,
  ...typedAnswer,
  render: (props) => <Dictation {...props} eyebrow="Write the word you hear" />,
});

/**
 * Dictation from a word bank: the sentence is heard, and written by putting
 * its words in order from a bank that also holds a few that do not belong.
 * Checked like a dictation, word by word.
 */
function BankDictation(props: ExerciseProps) {
  const { exercise, isChecked, diff, built, setBuilt, forms, setForms } = props;
  const line = exercise.context[0];
  const gender = line?.gender ?? "";
  useSayOnce(exercise.pl, gender, exercise.key);
  return (
    <>
      <Text variant="eyebrow">Write what you hear, from the words</Text>
      <div className="prompt-card listen-card">
        {line ? (
          <Text variant="caption" tone="faint">
            {line.speaker} says
          </Text>
        ) : null}
        <ListenButtons text={exercise.pl} gender={gender} />
      </div>
      {isChecked && diff.length > 0 ? (
        <DictationDiff words={diff} />
      ) : (
        <SentenceTiles
          exercise={exercise}
          built={built}
          forms={forms}
          checked={isChecked}
          onBuilt={setBuilt}
          onForms={setForms}
        />
      )}
    </>
  );
}

// Spec: DRILL-14
export const bankDictation = defineExercise({
  kinds: ["bankDictation"],
  revealOnRight: true,
  given: builtSentence,
  canSubmit: (exercise, state) => builtSentence(exercise, state).trim().length > 0,
  render: (props) => <BankDictation {...props} />,
});

/**
 * Sound pairs: one of two words is said; which was it? Either word can be
 * played from its box at any time; once answered, the other is said too, so
 * the two are heard side by side (SoundPairCard).
 */
function SoundPair(props: ExerciseProps) {
  const { exercise, isChecked, picked, setPicked } = props;
  const state = (option: string) =>
    !isChecked
      ? picked === option
        ? "picked"
        : "idle"
      : option === exercise.answer
        ? "right"
        : option === picked
          ? "wrong"
          : "idle";
  return (
    <>
      <Text variant="eyebrow">Which did you hear?</Text>
      <ListenCard said={exercise.answer} label={exercise.prompt} />
      <PairChoices words={exercise.pairs} state={state} answered={isChecked} onPick={setPicked} />
    </>
  );
}

export const soundPair = defineExercise({
  kinds: ["soundPair"],
  speakOnShow: true,
  ...pickedAnswer,
  render: (props) => <SoundPair {...props} />,
  verdictNote: (exercise) => {
    const said = exercise.pairs.find((p) => p.pl === exercise.answer);
    const other = exercise.pairs.find((p) => p.pl !== exercise.answer);
    if (!said || !other) return null;
    return <PairVerdictNote said={said} other={other} />;
  },
});
