import { useEffect, useRef, useState, useSyncExternalStore, type ReactElement } from "react";

import { IconButton, prefersReducedMotion } from "../design";
import { currentSaying, playbackFinished, speak, speakSlowly, stop, subscribeSaying } from "../lib/speech";
import { EqualizerIcon, MutedIcon, NoSignalIcon, PlayerIcon, SpeakerIcon, SlowIcon } from "./icons";

/**
 * A play button's states: idle, fetching its audio (a spinner), playing (a
 * stop icon: tapping it stops), or failed (says why).
 */
export function usePlayback(play: () => Promise<void>, onPlayed?: () => void) {
  const [busy, setBusy] = useState(false);
  const [playing, setPlaying] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);
  const alive = useRef(true);
  useEffect(
    () => () => {
      alive.current = false;
    },
    [],
  );

  async function toggle() {
    if (playing) {
      stop();
      setPlaying(false);
      return;
    }
    setFailure(null);
    setBusy(true);
    try {
      await play();
      onPlayed?.();
      if (!alive.current) return;
      setBusy(false);
      setPlaying(true);
      // Until it ends, is stopped, or another clip takes over.
      await playbackFinished();
    } catch (cause) {
      if (alive.current) setFailure(cause instanceof Error ? cause.message : "Could not play audio.");
    } finally {
      if (alive.current) {
        setBusy(false);
        setPlaying(false);
      }
    }
  }

  return { busy, playing, failure, toggle };
}

/** How long a line may take to start before its button says the audio is
 *  not coming through (`speech.late`). */
// Spec: SPEECH-15
const SPEECH_LATE_MS = 6000;

/**
 * Whether `text` is being said now — on its way, heard, late (asked for
 * `speech.late` ago and not started), or failed — whoever asked for it (a
 * card reading itself out, or a button).
 */
// Spec: SPEECH-15
export function useSaying(text: string): { phase: "loading" | "playing" | "late" | "failed"; error?: string } | null {
  const saying = useSyncExternalStore(subscribeSaying, currentSaying);
  const [, tick] = useState(0);
  const mine = saying && saying.text === text.trim() ? saying : null;
  const waitingSince = mine?.phase === "loading" ? mine.since : null;
  useEffect(() => {
    if (waitingSince === null) return undefined;
    const left = waitingSince + SPEECH_LATE_MS - Date.now();
    if (left <= 0) return undefined;
    const timer = window.setTimeout(() => tick((n) => n + 1), left);
    return () => window.clearTimeout(timer);
  }, [waitingSince]);
  if (!mine) return null;
  if (mine.phase === "loading" && Date.now() - mine.since >= SPEECH_LATE_MS) return { phase: "late" };
  return { phase: mine.phase, error: mine.error };
}

/** The icon of a play button whose line is being said, and what it says. */
export function sayingIcon(now: ReturnType<typeof useSaying>): { icon: ReactElement; label: string } | null {
  if (!now) return null;
  if (now.phase === "failed") return { icon: <MutedIcon />, label: now.error ?? "Could not play audio." };
  if (now.phase === "late") return { icon: <NoSignalIcon />, label: "The audio is not coming through — tap to try again" };
  return { icon: <EqualizerIcon still={prefersReducedMotion()} />, label: now.phase === "loading" ? "Getting the audio — tap to stop" : "Playing — tap to stop" };
}

/**
 * Plays a line of Spanish. Always shown — a button that silently vanishes is
 * more confusing than one that explains why it cannot play. Spins while the
 * first play of a line is being made, shows stop while it plays, and says why
 * on failure.
 */
export function SpeakButton({
  text,
  gender,
  label,
  size = "md",
  variant,
  onPlayed,
}: {
  text: string;
  /** "f" or "m" for dialogue lines; omitted elsewhere. */
  gender?: string;
  label?: string;
  size?: "sm" | "md";
  variant?: "tinted";
  /** After it played (its audio is stored by then). */
  onPlayed?: () => void;
}) {
  const { busy, playing, failure, toggle } = usePlayback(() => speak(text, gender), onPlayed);
  // Said by the card itself (or another button): the bars show it is on.
  const now = useSaying(text);
  const shown = !failure && !playing ? sayingIcon(now) : null;
  const active = now?.phase === "loading" || now?.phase === "playing";
  return (
    <IconButton
      icon={failure ? <MutedIcon /> : playing ? <PlayerIcon.stop size={16} /> : (shown?.icon ?? <SpeakerIcon />)}
      label={failure ?? (playing ? "Stop" : (shown?.label ?? label ?? `Listen to ${text}`))}
      size={size}
      variant={variant}
      loading={busy && !active}
      failed={Boolean(failure) || now?.phase === "failed" || now?.phase === "late"}
      pulse={active}
      onClick={active && !playing ? stop : toggle}
    />
  );
}

/**
 * Says a word with a play triangle instead of a speaker: for a box that is
 * itself a choice, where the triangle reads as "hear this one".
 */
export function PlayButton({ text, label, size = "md" }: { text: string; label?: string; size?: "sm" | "md" }) {
  const { busy, playing, failure, toggle } = usePlayback(() => speak(text));
  const now = useSaying(text);
  const shown = !failure && !playing ? sayingIcon(now) : null;
  const active = now?.phase === "loading" || now?.phase === "playing";
  return (
    <IconButton
      icon={failure ? <MutedIcon /> : playing ? <PlayerIcon.stop size={16} /> : (shown?.icon ?? <PlayerIcon.play size={18} />)}
      label={failure ?? (playing ? "Stop" : (shown?.label ?? label ?? `Play ${text}`))}
      size={size}
      variant="tinted"
      loading={busy && !active}
      failed={Boolean(failure) || now?.phase === "failed" || now?.phase === "late"}
      pulse={active}
      onClick={active && !playing ? stop : toggle}
    />
  );
}

/**
 * Plays a line slowly and clearly: its own version, made once and kept —
 * for a sentence that needs hearing properly. Stop while it plays.
 */
export function SlowButton({
  text,
  gender,
  size = "md",
  variant,
}: {
  text: string;
  gender?: string;
  size?: "sm" | "md";
  variant?: "tinted";
}) {
  const { busy, playing, failure, toggle } = usePlayback(() => speakSlowly(text, gender));
  return (
    <IconButton
      icon={failure ? <MutedIcon /> : playing ? <PlayerIcon.stop size={16} /> : <SlowIcon />}
      label={failure ?? (playing ? "Stop" : `Slowly: ${text}`)}
      size={size}
      variant={variant}
      loading={busy}
      failed={Boolean(failure)}
      onClick={toggle}
    />
  );
}
