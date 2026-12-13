import {
  InteractionResponseType,
  MessageFlags,
  Routes,
  type APIApplicationCommandInteraction,
} from "discord-api-types/v10";
import { rest } from "../../lib/rest";
import type { EventLogger, RawEnvelope } from "../../lib/types";

export async function handlePingInteraction(
  raw: RawEnvelope,
  d: APIApplicationCommandInteraction,
  _: EventLogger
): Promise<void> {
  const now = Date.now();
  const busTransitMs = Math.max(0, now - raw.received_at_ms);

  const restStart = performance.now();
  await rest.post(Routes.interactionCallback(d.id, d.token), {
    body: {
      type: InteractionResponseType.ChannelMessageWithSource,
      data: {
        content: `🏓 Pong! Bus/NATS: **${busTransitMs}ms** · Shard: **${raw.shard_id}**`,
        flags: MessageFlags.Ephemeral,
      },
    },
  });
  const restMs = Math.round(performance.now() - restStart);
}
