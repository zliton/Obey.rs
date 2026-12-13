import { REST } from "@discordjs/rest";
import { config } from "./config";

export const rest = new REST({ version: "10" }).setToken(config.discordToken);
