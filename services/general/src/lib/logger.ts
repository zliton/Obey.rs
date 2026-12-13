import pino from "pino";

export const logger = pino({
  name: "worker-general",
  level: process.env.LOG_LEVEL ?? "info",
  redact: ["token", "*.token", "authorization"],
});

export function createEventLogger(envelopeId: string, eventType: string) {
  return logger.child({
    envelope_id: envelopeId,
    event_t: eventType,
  });
}
