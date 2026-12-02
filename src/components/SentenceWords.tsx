import { useEffect, useMemo, useRef, useState, type MouseEvent } from "react";

import { Text } from "../design";
import { api, errorMessage } from "../lib/api";
import { hapticTick } from "../lib/haptics";
import { logEvent } from "../lib/learnLog";
import type { GlossWord, LessonId } from "../lib/schemas";
import { tokens } from "../lib/singAlong";
import { placeUnder, useDismiss, WordPopover, type Tapped } from "./WordPopover";

/*
 * A Spanish sentence on a card, every word of it tappable for its meaning:
 * the learner's own words from their words, any other looked up in the
 * sentence by the writing partner's model. The one or two hardest words —
 * not the learner's, the longest first, small grammar words left out —
 * have a discreet box around them, so it is clear that words can be tapped.
 */

/** Words too small to be the hard ones (they are still tappable). */
const SMALL = new Set([
  "el", "la", "los", "las", "un", "una", "unos", "unas", "de", "del", "a", "al", "en", "y", "o", "que", "es", "son",
  "está", "están", "con", "por", "para", "no", "sí", "se", "me", "te", "lo", "le", "nos", "os", "les", "mi", "tu",
  "su", "muy", "más", "pero", "como", "yo", "tú", "él", "ella", "hay",
]);
/** How many words get the hint box. */
const HINTS = 2;

/** Each sentence's glossary, fetched once per lesson. */
const glossaries = new Map<string, Promise<GlossWord[]>>();
/** Words looked up in their sentence, kept for the session. */
const lookedUp = new Map<string, GlossWord>();

function glossaryOf(lessonId: LessonId | null, text: string): Promise<GlossWord[]> {
  const key = `${lessonId ?? ""}\u0001${text}`;
  let found = glossaries.get(key);
  if (!found) {
    found = api.sentenceGlossary(lessonId, text).catch(() => []);
    glossaries.set(key, found);
  }
  return found;
}

// Spec: DRILL-21
export function SentenceWords({
  text,
  lessonId,
  variant = "lead",
}: {
  text: string;
  lessonId: LessonId | null;
  variant?: "lead" | "title";
}) {
  const box = useRef<HTMLDivElement>(null);
  const [known, setKnown] = useState<Map<string, GlossWord>>(new Map());
  const [tapped, setTapped] = useState<Tapped | null>(null);
  const [lookup, setLookup] = useState<{ form: string; gloss: GlossWord | null; pending: boolean; failed?: string } | null>(null);
  useDismiss(tapped !== null, () => setTapped(null), ".sentence-word");

  useEffect(() => {
    let live = true;
    setTapped(null);
    void glossaryOf(lessonId, text).then((words) => {
      if (live) setKnown(new Map(words.map((g) => [g.form, g])));
    });
    return () => {
      live = false;
    };
  }, [lessonId, text]);

  const words = useMemo(() => tokens(text), [text]);
  // The hardest: not the learner's, the longest first, small words left out.
  const hints = useMemo(() => {
    const candidates = [...new Set(words.map((t) => t.form))].filter(
      (form) => form.length >= 4 && !SMALL.has(form) && !known.has(form),
    );
    candidates.sort((a, b) => b.length - a.length);
    return new Set(candidates.slice(0, HINTS));
  }, [words, known]);

  function tap(event: MouseEvent<HTMLElement>, key: string, word: string, form: string) {
    event.stopPropagation();
    const container = box.current;
    if (!container) return;
    if (tapped?.key === key) {
      setTapped(null);
      return;
    }
    hapticTick();
    logEvent({ kind: "meaning_tapped", details: { word: form.slice(0, 80), source: "card" } });
    setTapped({ key, word, form, line: text, gloss: null, ...placeUnder(event.currentTarget, container) });
    if (known.has(form)) return;
    const cached = lookedUp.get(`${text}\u0001${form}`);
    if (cached) {
      setLookup({ form, gloss: cached, pending: false });
      return;
    }
    setLookup({ form, gloss: null, pending: true });
    api
      .glossInContext(text, form)
      .then((gloss) => {
        lookedUp.set(`${text}\u0001${form}`, gloss);
        setLookup((now) => (now?.form === form ? { form, gloss, pending: false } : now));
      })
      .catch((cause) => {
        setLookup((now) => (now?.form === form ? { form, gloss: null, pending: false, failed: errorMessage(cause) } : now));
      });
  }

  const shown = tapped ? (known.get(tapped.form) ?? (lookup?.form === tapped.form ? lookup.gloss : null)) : null;
  return (
    <div className="sentence-words" ref={box}>
      <Text variant={variant} weight="bold" as="p" selectable>
        {words.map((t, k) => {
          const key = `${k}`;
          if (!t.form) return <span key={key}>{t.before + t.word + t.after}</span>;
          return (
            <span key={key}>
              {t.before}
              <span
                className="sentence-word"
                data-hint={hints.has(t.form) || undefined}
                data-open={tapped?.key === key || undefined}
                onClick={(event) => tap(event, key, t.word, t.form)}
              >
                {t.word}
              </span>
              {t.after}
            </span>
          );
        })}
      </Text>
      {tapped ? (
        <WordPopover
          tapped={tapped}
          gloss={shown}
          pending={!shown && lookup?.form === tapped.form && lookup.pending}
          failed={lookup?.form === tapped.form ? lookup.failed : undefined}
        />
      ) : null}
    </div>
  );
}
