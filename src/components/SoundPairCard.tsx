import { useEffect } from "react";

import { Text } from "../design";
import { speakQuietly, speak } from "../lib/speech";
import { MutedIcon, PlayerIcon, WaveIcon } from "./icons";
import { PlayButton, sayingIcon, usePlayback, useSaying } from "./ui";

/*
 * A sound-pair card, as a lesson and the Sound pairs quick game show it: the
 * word that was said, to play again; the two words of the pair, each a
 * choice with its own play button; and, once answered, the verdict's line
 * with a play button for the word that was said.
 */

/** How long after the verdict's chime the other word of the pair is said. */
const OTHER_AFTER_MS = 700;

export interface PairWord {
  pl: string;
  en: string;
}

/**
 * The word that was said, as one big button: what to listen for on the
 * left, like a label, and play on the right. Tapping anywhere says it again.
 */
// Spec: SPK-13
export function ListenCard({ said, label }: { said: string; label: string }) {
  const { busy, playing, failure, toggle } = usePlayback(() => speak(said));
  // Read out as the card appears: the bars show it is on its way.
  const now = useSaying(said);
  const shown = !failure && !playing ? sayingIcon(now) : null;
  return (
    <button
      type="button"
      className="prompt-card listen-card pair-listen"
      data-playing={playing || undefined}
      aria-label={playing ? "Stop" : "Play it again"}
      onClick={() => void toggle()}
    >
      <span className="pair-listen__meta">
        <span className="pair-listen__wave">
          <WaveIcon />
        </span>
        <span className="pair-listen__text">
          <Text as="span" weight="bold">
            Listen
          </Text>
          <Text as="span" variant="caption" tone="faint">
            {failure ?? (now?.phase === "late" ? "The audio is not coming through" : now?.error) ?? `for ${label}`}
          </Text>
        </span>
      </span>
      <span
        className="icon-button pair-listen__play"
        data-variant="tinted"
        data-size="lg"
        data-failed={failure || now?.phase === "late" || now?.phase === "failed" ? true : undefined}
        data-pulse={now?.phase === "loading" || now?.phase === "playing" ? true : undefined}
        aria-hidden="true"
      >
        {failure ? (
          <MutedIcon />
        ) : playing ? (
          <PlayerIcon.stop size={18} />
        ) : shown ? (
          shown.icon
        ) : busy ? (
          <span className="spinner" />
        ) : (
          <PlayerIcon.play size={22} />
        )}
      </span>
    </button>
  );
}

/**
 * The two words of the pair. Tapping a word answers; its play button only
 * says it, as often as wanted, before and after answering.
 */
// Spec: SPK-13
export function PairChoices({
  words,
  state,
  answered,
  onPick,
}: {
  words: PairWord[];
  state: (pl: string) => string;
  answered: boolean;
  onPick: (pl: string) => void;
}) {
  return (
    <div className="pair-options">
      {words.map((word) => (
        <div key={word.pl} className="option pair-option" data-state={state(word.pl)}>
          <button type="button" className="pair-option__pick" disabled={answered} onClick={() => onPick(word.pl)}>
            <span className="pair-option__pl">{word.pl}</span>
            <span className="pair-option__en">{word.en}</span>
          </button>
          <PlayButton text={word.pl} label={`Play ${word.pl}`} size="sm" />
        </div>
      ))}
    </div>
  );
}

/**
 * The verdict's line for a sound pair: which word it was, and a play button
 * that says only that word. The other word is said once, on its own, as the
 * verdict comes, so the two are heard side by side.
 */
// Spec: SPK-13
export function PairVerdictNote({ said, other }: { said: PairWord; other: PairWord }) {
  useEffect(() => {
    const timer = window.setTimeout(() => speakQuietly(other.pl), OTHER_AFTER_MS);
    return () => window.clearTimeout(timer);
  }, [other.pl]);
  return (
    <div className="pair-verdict">
      <Text variant="small" selectable>
        It was <strong>{said.pl}</strong> ({said.en}) — now hear <strong>{other.pl}</strong> ({other.en}).
      </Text>
      <PlayButton text={said.pl} label={`Play ${said.pl}`} />
    </div>
  );
}
