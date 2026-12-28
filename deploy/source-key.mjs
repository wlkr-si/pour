import { createHash } from "node:crypto"

export function sourceKey(s) {
  const [address, ...query] = s.split("#",1)[0].split("?")
  const [,, host, ...path] = address.split("/")
  const authority = host.toLowerCase().replace(s.startsWith("http://") ? /:80$/ : /:443$/, "").replace(/^www\.(?=[^.]+\.)/, "")
  const route = path.join("/")
  const fields = query.join("?").split("&").filter(field => {
    const key = field.split("=",1)[0].toLowerCase()
    return field && !key.startsWith("utm_") && !["gclid","fbclid"].includes(key)
  })
  fields.sort((a,b) => Buffer.compare(Buffer.from(a), Buffer.from(b)))
  return createHash("sha256").update(authority+"/"+route.replace(/\/$/,"")+"?"+fields.join("&")).digest("hex")
}
