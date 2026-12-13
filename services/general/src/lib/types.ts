import type {
  GatewayInteractionCreateDispatchData,
  GatewayMessageCreateDispatchData,
} from "discord-api-types/v10";
import type { createEventLogger } from "./logger";

export type EventLogger = ReturnType<typeof createEventLogger>;

export type RawEnvelope =
  | {
      id: string;
      shard_id: number;
      received_at_ms: number;
      event: {
        t: "INTERACTION_CREATE";
        d: GatewayInteractionCreateDispatchData;
      };
    }
  | {
      id: string;
      shard_id: number;
      received_at_ms: number;
      event: {
        t: "MESSAGE_CREATE";
        d: GatewayMessageCreateDispatchData;
      };
    };
