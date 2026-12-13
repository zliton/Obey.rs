import "dotenv/config";

function requireEnv(name: string): string {
  const val = process.env[name]?.trim();
  if (!val) {
    throw new Error(`Missing required environment variable: ${name}`);
  }
  return val;
}

export const config = {
  natsServers: (process.env.NATS_URL ?? "nats://127.0.0.1:4222")
    .split(",")
    .map((s) => s.trim())
    .filter(Boolean),
  subject: process.env.NATS_SUBJECT ?? "commands.general",
  queueGroup: process.env.NATS_QUEUE_GROUP ?? "worker-general",
  commandPrefix: process.env.COMMAND_PREFIX ?? "!",
  discordToken: requireEnv("DISCORD_TOKEN"),
  nodeEnv: process.env.NODE_ENV ?? "development",
};
