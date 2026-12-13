import { bus } from "../bus";
import { createEventLogger } from "./logger";
import type { RawEnvelope } from "./types";

export function dispatchEnvelope(envelope: RawEnvelope): void {
  const log = createEventLogger(envelope.id, envelope.event.t);

  switch (envelope.event.t) {
    case "INTERACTION_CREATE":
      bus.emit("INTERACTION_CREATE", envelope, envelope.event.d, log);
      break;

    case "MESSAGE_CREATE":
      bus.emit("MESSAGE_CREATE", envelope, envelope.event.d, log);
      break;
  }
}
