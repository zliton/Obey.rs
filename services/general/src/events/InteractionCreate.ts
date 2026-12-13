import { InteractionType, type APIApplicationCommandInteraction } from "discord-api-types/v10";
import { bus } from "../bus";
import { handlePingInteraction } from "../commands/slash/ping";

bus.on("INTERACTION_CREATE", async (raw, d, log) => {
  try {
    if (d.type !== undefined && d.type !== InteractionType.ApplicationCommand) {
      return;
    }

    if (!("data" in d) || !d.data || !("name" in d.data) || typeof d.data.name !== "string") {
      return;
    }

    const commandName = d.data.name.toLowerCase();

    switch (commandName) {
      case "help":
        await handlePingInteraction(raw, d as APIApplicationCommandInteraction, log);
        break;

      default:
        log.warn({ command: commandName }, "comando slash sin handler en worker-general");
        break;
    }
  } catch (err) {
    log.error({ err, interaction_id: d.id }, "error procesando INTERACTION_CREATE");
  }
});
