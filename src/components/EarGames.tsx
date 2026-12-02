import { useEffect, useRef, useState, type ReactNode } from "react";

import { useAutoAdvance } from "../lib/autoAdvance";

import { Badge, Banner, Button, Field, Stack, Text } from "../design";
import { beginCard, endCard, takeSignals } from "../lib/learnLog";
import { api, errorMessage } from "../lib/api";
import { hapticRight, hapticWrong } from "../lib/haptics";
import { playCorrect, playWrong } from "../lib/sounds";
import { speakQuietly } from "../lib/speech";
import type { DictationChecked, DictationItem, SoundRound } from "../lib/schemas";
import { DictationDiff, ListenButtons, useSayOnce } from "./Listen";
import { ListenCard, PairChoices, PairVerdictNote } from "./SoundPairCard";
import { SpeakPanel, type Attempt } from "./Speak";
import { SpeakButton } from "./ui";

/*
 * The quick games for the ear (screens/QuickGames.tsx): Dictation — five
 * sentences met in lessons, said, written down, compared word by word — and
 * Sound pairs — which of two near words was said. Each reports how many
 * were missed when the last is done. And one for the voice: Say it — five
 * sentences met, said aloud and heard (speaking.rs).
 */

/** "3 of 5" and the misses so far, above a game for the ear. */
function Tally({ at, of, misses }: { at: number; of: number; misses: number }) {
  return (
    <div className="game-bar">
      <Badge tone="sky">
        {at} of {of}
      </Badge>
      <Badge tone="neutral">{misses === 0 ? "No misses" : `${misses} missed`}</Badge>
    </div>
  );
}

/** The verdict after one: right or not, popping in as in a lesson. */
function Verdict({ correct, children }: { correct: boolean; children?: ReactNode }) {
  return (
    <div className="verdict pop" data-correct={correct}>
      <Text weight="bold">{correct ? "¡Muy bien! ✓" : "Not quite"}</Text>
      {children}
    </div>
  );
}

export function DictationGame({
  sentences,
  onStart,
  onDone,
}: {
  sentences: DictationItem[];
  onStart: () => void;
  onDone: (misses: number) => void;
}) {
  const [index, setIndex] = useState(0);
  const [typed, setTyped] = useState("");
  const [checked, setChecked] = useState<DictationChecked | null>(null);
  const [misses, setMisses] = useState(0);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const input = useRef<HTMLInputElement>(null);
  const item = sentences[index];
  const run = useRef(`game:dictation:${Date.now()}`);
  useSayOnce(item.pl, "", `${index}`);
  // Spec: DRILL-20
  const autoNext = useAutoAdvance(checked?.correct ?? false, index);
  useEffect(() => {
    beginCard(`${run.current}:${index}`);
    return () => endCard();
  }, [index]);

  useEffect(() => {
    onStart();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  useEffect(() => {
    const timer = window.setTimeout(() => input.current?.focus(), 120);
    return () => window.clearTimeout(timer);
  }, [index]);

  async function check() {
    if (!typed.trim() || busy) return;
    setBusy(true);
    setError(null);
    try {
      // Graded in Rust and written to the learning log with its mistake.
      const result = await api.quickGameAnswer({ game: "dictation", itemId: item.id, expected: item.pl, given: typed, run: run.current, signals: takeSignals(), card: { key: `dictation:${item.id}`, position: index + 1, ofCards: sentences.length } });
      setChecked(result);
      if (result.correct) {
        playCorrect();
        hapticRight();
      } else {
        playWrong();
        hapticWrong();
        setMisses((n) => n + 1);
      }
      // Heard once more, now with the words in front of you.
      window.setTimeout(() => speakQuietly(item.pl), result.correct ? 350 : 600);
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      setBusy(false);
    }
  }

  function next() {
    if (index + 1 < sentences.length) {
      setIndex(index + 1);
      setTyped("");
      setChecked(null);
    } else {
      onDone(misses);
    }
  }

  const last = index + 1 === sentences.length;
  return (
    <>
      <Tally at={index + 1} of={sentences.length} misses={misses} />
      {error ? <Banner tone="error">{error}</Banner> : null}
      <div key={index} className="exercise-in" onPointerDown={autoNext.hold} onWheel={autoNext.hold}>
        <Stack gap={4}>
          <Text variant="eyebrow">Write what you hear</Text>
          <div className="prompt-card listen-card">
            <ListenButtons text={item.pl} />
          </div>
          {checked ? (
            <>
              <DictationDiff words={checked.words} />
              <Verdict correct={checked.correct}>
                <Text variant="small" selectable>
                  {item.pl} — {item.meaning}
                </Text>
              </Verdict>
            </>
          ) : (
            <Field label="What you heard" hint="Accents are optional: missing ones are pointed out.">
              <input
                ref={input}
                value={typed}
                placeholder="Type here"
                autoCapitalize="none"
                autoCorrect="off"
                spellCheck={false}
                onChange={(event) => setTyped(event.target.value)}
                onKeyDown={(event) => {
                  if (event.key === "Enter") {
                    event.preventDefault();
                    void check();
                  }
                }}
              />
            </Field>
          )}
        </Stack>
      </div>
      {checked ? (
        <Button variant="success" size="lg" wide onClick={next} countdown={autoNext.countdown}>
          {last ? "Finish" : "Next"}
        </Button>
      ) : (
        <Button variant="primary" size="lg" wide loading={busy} disabled={!typed.trim()} onClick={() => void check()}>
          Check
        </Button>
      )}
    </>
  );
}

export function SoundsGame({
  rounds,
  onStart,
  onDone,
}: {
  rounds: SoundRound[];
  onStart: () => void;
  onDone: (misses: number) => void;
}) {
  const [index, setIndex] = useState(0);
  const [picked, setPicked] = useState<string | null>(null);
  const [misses, setMisses] = useState(0);
  const round = rounds[index];
  const run = useRef(`game:sounds:${Date.now()}`);
  useSayOnce(round.said, "", `${index}`);
  useEffect(() => {
    beginCard(`${run.current}:${index}`);
    return () => endCard();
  }, [index]);
  const other = round.said === round.a ? round.b : round.a;
  // Spec: DRILL-20
  const autoNext = useAutoAdvance(picked !== null && picked === round.said, index);

  useEffect(() => {
    onStart();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  function pick(word: string) {
    if (picked !== null) return;
    setPicked(word);
    // Graded here for the moment; logged (and classified) in Rust.
    void api
      .quickGameAnswer({ game: "sounds", itemId: round.id ?? undefined, expected: round.said, given: word, options: [round.a, round.b], run: run.current, signals: takeSignals(), card: { key: `sounds:${round.a}/${round.b}`, position: index + 1, ofCards: rounds.length } })
      .catch(() => undefined);
    if (word === round.said) {
      playCorrect();
      hapticRight();
    } else {
      playWrong();
      hapticWrong();
      setMisses((n) => n + 1);
    }
  }

  function next() {
    if (index + 1 < rounds.length) {
      setIndex(index + 1);
      setPicked(null);
    } else {
      onDone(misses);
    }
  }

  const words = [
    { pl: round.a, en: round.aEn },
    { pl: round.b, en: round.bEn },
  ];
  const state = (word: string) =>
    picked === null ? "idle" : word === round.said ? "right" : word === picked ? "wrong" : "idle";
  const meaning = (word: string) => (word === round.a ? round.aEn : round.bEn);
  return (
    <>
      <Tally at={index + 1} of={rounds.length} misses={misses} />
      <div key={index} className="exercise-in" onPointerDown={autoNext.hold} onWheel={autoNext.hold}>
        <Stack gap={4}>
          <Text variant="eyebrow">Which did you hear?</Text>
          <ListenCard said={round.said} label={round.label} />
          <PairChoices words={words} state={state} answered={picked !== null} onPick={pick} />
          {picked !== null ? (
            <Verdict correct={picked === round.said}>
              <PairVerdictNote said={{ pl: round.said, en: meaning(round.said) }} other={{ pl: other, en: meaning(other) }} />
            </Verdict>
          ) : null}
        </Stack>
      </div>
      {picked !== null ? (
        <Button variant="success" size="lg" wide onClick={next} countdown={autoNext.countdown}>
          {index + 1 === rounds.length ? "Finish" : "Next"}
        </Button>
      ) : null}
    </>
  );
}

/**
 * Say it: five sentences met, each shown and said aloud as often as you
 * like; the best go counts, and the first go heard right moves on to the
 * verdict. A sentence skipped (or a microphone refused) is left out of the
 * score, not missed.
 */
export function SayGame({
  sentences,
  onStart,
  onDone,
}: {
  sentences: DictationItem[];
  onStart: () => void;
  onDone: (misses: number, played: number) => void;
}) {
  const [index, setIndex] = useState(0);
  const [best, setBest] = useState<Attempt | null>(null);
  const [done, setDone] = useState(false);
  const [misses, setMisses] = useState(0);
  const [skipped, setSkipped] = useState(0);
  // Spec: DRILL-20
  const autoNext = useAutoAdvance(done && (best?.spoken.correct ?? false), index);
  const item = sentences[index];
  const run = useRef(`game:say:${Date.now()}`);
  useEffect(() => {
    beginCard(`${run.current}:${index}`);
    return () => endCard();
  }, [index]);

  useEffect(() => {
    onStart();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  function settle(attempt: Attempt | null) {
    if (done || !attempt) return;
    setDone(true);
    void api
      .quickGameAnswer({ game: "say", itemId: item.id, expected: item.pl, given: attempt.heard, run: run.current, signals: takeSignals(), card: { key: `say:${item.id}`, position: index + 1, ofCards: sentences.length } })
      .catch(() => undefined);
    if (attempt.spoken.correct) {
      playCorrect();
      hapticRight();
    } else {
      playWrong();
      hapticWrong();
      setMisses((n) => n + 1);
    }
  }

  function next(skippedNow = 0) {
    const left = skipped + skippedNow;
    if (index + 1 < sentences.length) {
      setIndex(index + 1);
      setBest(null);
      setDone(false);
      setSkipped(left);
    } else {
      onDone(misses, sentences.length - left);
    }
  }

  const last = index + 1 === sentences.length;
  return (
    <>
      <Tally at={index + 1} of={sentences.length} misses={misses} />
      <div key={index} className="exercise-in" onPointerDown={autoNext.hold} onWheel={autoNext.hold}>
        <Stack gap={4}>
          <Text variant="eyebrow">Say it</Text>
          <div className="prompt-card">
            <Text variant="title" weight="bold" selectable>
              {item.pl}
            </Text>
            <SpeakButton text={item.pl} variant="tinted" label="Hear it first" />
            <Text variant="caption" tone="faint">
              {item.meaning}
            </Text>
          </div>
          <SpeakPanel
            expected={item.pl}
            locked={done}
            onBest={setBest}
            onRight={settle}
            onSkip={() => next(1)}
            skipLabel="Skip this one"
          />
          {done && best ? <Verdict correct={best.spoken.correct} /> : null}
        </Stack>
      </div>
      {done ? (
        <Button variant="success" size="lg" wide onClick={() => next()} countdown={autoNext.countdown}>
          {last ? "Finish" : "Next"}
        </Button>
      ) : (
        <Button variant="primary" size="lg" wide disabled={!best} onClick={() => settle(best)}>
          Done
        </Button>
      )}
    </>
  );
}
