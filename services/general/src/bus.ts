import { EventEmitter } from "node:events";
import type {
  GatewayInteractionCreateDispatchData,
  GatewayMessageCreateDispatchData,
} from "discord-api-types/v10";
import type { EventLogger, RawEnvelope } from "./lib/types";

export interface DiscordEventBusMap {
  INTERACTION_CREATE: [RawEnvelope,GatewayInteractionCreateDispatchData, EventLogger];
  MESSAGE_CREATE: [RawEnvelope,GatewayMessageCreateDispatchData, EventLogger];
}

class TypedDiscordBus extends EventEmitter<DiscordEventBusMap> {}

export const bus = new TypedDiscordBus();
