import { createPublicKey } from "node:crypto"
import { readFileSync } from "node:fs"
import { createClerkClient, verifyToken } from "@clerk/backend"

async function subject() {
  const token = readFileSync(0, "utf8").trim()
  const secretKey = process.env.CLERK_SECRET_KEY
  const publishableKey = process.env.CLERK_PUBLISHABLE_KEY
  const jwks = new URL(process.env.CLERK_JWKS_URL)
  const origin = new URL(process.env.POUR_REGISTRY).origin
  const host = Buffer.from(publishableKey.replace(/^pk_(test|live)_/, ""), "base64").toString().replace(/\$$/, "")
  if (jwks.protocol !== "https:" || jwks.hostname !== host || jwks.username || jwks.password) throw Error()
  const header = JSON.parse(Buffer.from(token.split(".")[0], "base64url"))
  if (header.alg !== "RS256" || typeof header.kid !== "string") throw Error()
  const response = await fetch(jwks, {redirect:"error", signal:AbortSignal.timeout(4500)})
  if (!response.ok) throw Error()
  const key = (await response.json()).keys.find(k => k.kid === header.kid && k.kty === "RSA" && (!k.use || k.use === "sig"))
  if (!key) throw Error()
  const jwtKey = createPublicKey({key, format:"jwk"}).export({format:"pem",type:"spki"})
  const claims = await verifyToken(token, {jwtKey, authorizedParties:[origin]})
  if (claims.iss !== jwks.origin || (claims.azp && claims.azp !== origin) || !claims.sid || !claims.sub || !claims.exp || claims.sts === "pending") throw Error()
  const client = createClerkClient({secretKey,publishableKey})
  const session = await client.sessions.getSession(claims.sid)
  if (session.status !== "active" || session.userId !== claims.sub) throw Error()
  return claims.sub
}

subject().then(id => process.stdout.write(id)).catch(() => { process.exitCode = 1 })
