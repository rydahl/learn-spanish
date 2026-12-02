import { useLayoutEffect, useRef } from "react";

import { IconButton } from "../design";
import { canRecord } from "../lib/mic";
import { SendIcon } from "./icons";
import { DictateButton } from "./Speak";

/**
 * The box a chat message is written in, with its send button. Return sends
 * (the keyboard's return key says "send"), Shift+Return makes a new line,
 * and a return that confirms a word being composed (an IME) is left alone.
 * The box grows with what is written, up to a few lines.
 * With `dictate`, a mic beside it writes what is said into the box, to read
 * over before sending.
 */
export function Composer({
  draft,
  setDraft,
  placeholder,
  disabled,
  canSend = true,
  dictate = false,
  onSend,
}: {
  draft: string;
  setDraft: (text: string) => void;
  placeholder: string;
  /** No writing at all (nothing to answer yet). */
  disabled?: boolean;
  /** Writing is fine but sending is not (a reply is still coming). */
  canSend?: boolean;
  /** A mic that writes what is said into the box. */
  dictate?: boolean;
  onSend: (text: string) => void;
}) {
  const ref = useRef<HTMLTextAreaElement>(null);
  const sendable = !disabled && canSend && draft.trim().length > 0;

  useLayoutEffect(() => {
    const box = ref.current;
    if (!box) return;
    box.style.height = "auto";
    box.style.height = `${box.scrollHeight + box.offsetHeight - box.clientHeight}px`;
  }, [draft]);

  return (
    <div className="composer">
      <textarea
        ref={ref}
        rows={1}
        value={draft}
        placeholder={placeholder}
        disabled={disabled}
        enterKeyHint="send"
        onChange={(event) => setDraft(event.target.value)}
        // Spec: SHELL-27
        onKeyDown={(event) => {
          if (event.key !== "Enter" || event.shiftKey || event.nativeEvent.isComposing) return;
          event.preventDefault();
          if (sendable) onSend(draft);
        }}
      />
      {dictate && canRecord() ? (
        <DictateButton
          disabled={disabled}
          onText={(text) => {
            const before = ref.current?.value ?? draft;
            setDraft(before.trim() ? `${before.trimEnd()} ${text}` : text);
            ref.current?.focus();
          }}
        />
      ) : null}
      <IconButton
        variant="primary"
        icon={<SendIcon />}
        label="Send"
        // One tap sends: the box keeps focus, so the keyboard stays up.
        keepFocus
        disabled={!sendable}
        onClick={() => onSend(draft)}
      />
    </div>
  );
}
