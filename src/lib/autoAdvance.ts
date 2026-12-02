import { useEffect, useState } from "react";

/** How long the button to move on counts down after a right answer (`drill.auto-advance`). */
// Spec: DRILL-20
export const AUTO_ADVANCE_MS = 5000;

/**
 * The count of a button that moves on by itself: running while `active`
 * (a right answer's verdict is up) until the learner touches the card,
 * which `hold` records; a new card (`card`) starts it afresh. Pass the
 * returned `countdown` to the Button and `hold` to the card's pointer and
 * wheel events.
 */
// Spec: DRILL-20
export function useAutoAdvance(active: boolean, card: unknown): { countdown: number | undefined; hold: () => void } {
  const [held, setHeld] = useState(false);
  useEffect(() => setHeld(false), [card]);
  return {
    countdown: active && !held ? AUTO_ADVANCE_MS : undefined,
    hold: () => {
      if (active) setHeld(true);
    },
  };
}
