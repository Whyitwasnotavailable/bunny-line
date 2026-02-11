export function verifySignature(
  secret: string,
  body: Buffer,
  signature: string
): boolean;

export function verifyAndParseJson(
  secret: string,
  body: Buffer,
  signature: string
): string;
