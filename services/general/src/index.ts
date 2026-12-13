import { connect } from "@nats-io/transport-node";
import { config } from "./lib/config";
import { logger } from "./lib/logger";
import { dispatchEnvelope } from "./lib/dispatcher";
import type { RawEnvelope } from "./lib/types";

import "./events/InteractionCreate";
import "./events/MessageCreate";

const decoder = new TextDecoder();

async function main() {
  const nc = await connect({
    servers: config.natsServers,
  });

  logger.info(
    {
      servers: config.natsServers,
      subject: config.subject,
      queue: config.queueGroup,
    },
    "connected to nats"
  );

  const sub = nc.subscribe(config.subject, {
    queue: config.queueGroup,
  });

  const shutdown = async (_: string) => {
    sub.unsubscribe();
    await nc.drain();
    process.exit(0);
  };

  process.on("SIGINT", () => void shutdown("SIGINT"));
  process.on("SIGTERM", () => void shutdown("SIGTERM"));

  for await (const msg of sub) {
    let envelope: RawEnvelope;
    try {
      const rawText = decoder.decode(msg.data);
      envelope = JSON.parse(rawText) as RawEnvelope;
      logger.info(envelope, "received this message")
    } catch (err) {
      logger.error({ err, subject: msg.subject }, "payload invalided");
      continue;
    }

    try {
      dispatchEnvelope(envelope);
    } catch (err) {
      logger.error(
        {
          err,
          envelope_id: envelope.id,
          event_t: envelope.event?.t,
          subject: msg.subject,
        },
        "error emitting event to bus"
      );
    }
  }

  await nc.closed();
}

main().catch((err) => {
  logger.error(err, "fatal error initializing process")
  process.exit(1);
});
