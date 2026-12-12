# Testing ChatCraft against ESS Community

[ESS Community](https://github.com/element-hq/ess-helm) is Element's self-hosted
Matrix stack: Synapse, Matrix Authentication Service (MAS), PostgreSQL and
well-known delegation, installed with Helm. This folder runs ChatCraft's real
Matrix backend against it.

**Result (2026-12-12, chart 26.12.2, Synapse 1.167, MAS 1.31): 23 of 23 smoke
steps pass**, see `smoke-result.txt`. The app itself was also checked by hand:
password login, restoring the session after restart, the server and channel
lists, an encrypted DM, the member list and sending a message.

![ChatCraft signed in to ESS Community](../../docs/ess.png)

## What the smoke test covers

`crates/chatcraft-matrix/examples/smoke.rs` starts two copies of the backend the
app uses (`chatcraft_matrix::connect`), signs in as two users and checks each
step from the other user's side: password login through MAS, creating a server
(space) and a channel in it, invites, accepting them, markdown messages, replies,
threads, reactions and removing them, edits, typing, pins, the member list with
roles, file upload and download, deleting a message, history, an end-to-end
encrypted DM decrypted by the other user, display names, restoring the session
from disk and logging out.

## What it found and fixed

- **Room creation failed on a 429.** matrix-sdk never retries `createRoom`, so a
  rate-limited "open DM" just failed. ChatCraft now retries room creation (DMs,
  servers, channels) after the delay the server asks for. That is safe because a
  429 means nothing was created.
- **New encrypted rooms showed as unencrypted.** Right after a join the room's
  encryption state isn't synced yet. ChatCraft now asks the server once when it
  joins, accepts an invite or opens a DM. This is not done during sync, where it
  would wait on the store lock.
- **Names in system messages.** "Bob (smoke) Bob (smoke) joined" and raw user ids
  in "@alice:… invited Bob". System texts now never name the actor, and the
  sender's display name is always shown first.

## Run it

You need Docker, [k3d](https://k3d.io), Helm and kubectl.

```sh
# 1. A local cluster with ports 80 and 443
k3d cluster create ess -p "80:80@loadbalancer" -p "443:443@loadbalancer" --wait

# 2. A test CA and a certificate for ess.localhost and *.ess.localhost
openssl req -x509 -newkey rsa:2048 -nodes -days 30 -keyout ca.key -out ca.crt -subj "/CN=ESS test CA"
openssl req -newkey rsa:2048 -nodes -keyout tls.key -out tls.csr -subj "/CN=ess.localhost"
printf "subjectAltName=DNS:ess.localhost,DNS:*.ess.localhost\nextendedKeyUsage=serverAuth\n" > ext.cnf
openssl x509 -req -in tls.csr -CA ca.crt -CAkey ca.key -CAcreateserial -days 30 -extfile ext.cnf -out tls.crt
kubectl create namespace ess
kubectl -n ess create secret tls ess-certificate --cert=tls.crt --key=tls.key

# 3. ESS Community
helm upgrade --install -n ess ess oci://ghcr.io/element-hq/ess-helm/matrix-stack \
  --version 26.12.2 -f checks/ess/values.yaml --wait

# 4. Two users (registration is closed; MAS creates them)
for u in alice bob; do
  kubectl exec -n ess deploy/ess-matrix-authentication-service -c matrix-authentication-service -- \
    mas-cli manage register-user -y --ignore-password-complexity -p "<password for $u>" "$u"
done

# 5. Name resolution and trust for the test CA
echo "127.0.0.1 ess.localhost synapse.ess.localhost mas.ess.localhost" | sudo tee -a /etc/hosts
cat /etc/ssl/certs/ca-certificates.crt ca.crt > bundle.crt

# 6. The smoke test
SSL_CERT_FILE=$PWD/bundle.crt CHATCRAFT_HS=ess.localhost \
CHATCRAFT_USER1=alice CHATCRAFT_PASS1=... CHATCRAFT_USER2=bob CHATCRAFT_PASS2=... \
  cargo run -p chatcraft-matrix --example smoke
```

To use the app itself, start it with the same `SSL_CERT_FILE` and log in with
homeserver `ess.localhost`. If you use an HTTP proxy, add `.localhost` to `NO_PROXY`.

### Sandboxes and older hosts

These were needed in the cloud sandbox this was first run in. A normal Linux
machine shouldn't need them.

- **cgroup v1:** Kubernetes 1.35's kubelet refuses to start on it. Add
  `--k3s-arg "--kubelet-arg=fail-cgroupv1=false@server:0"` to `k3d cluster create`.
- **`oom_score_adj` can't be lowered** (sandbox sees "failed to update
  /proc/self/oom_score_adj"): mount a containerd drop-in with
  `restrict_oom_score_adj = true` under `[plugins.'io.containerd.cri.v1.runtime']`
  into `/var/lib/rancher/k3s/agent/etc/containerd/config-v3.toml.d/`.
- **A TLS-intercepting proxy:** mount its CA bundle over
  `/etc/ssl/certs/ca-certificates.crt` in the k3s node so image pulls work.
- **No IPv6:** keep `networking.ipFamily: ipv4` (already in `values.yaml`).

## Limits

- One homeserver and no federation.
- Voice and video were not tested: Matrix RTC was turned off, and ChatCraft has no calling yet.
- Logging in to MAS through OIDC (the "next-gen auth" flow) isn't implemented.
  ChatCraft uses MAS's password login compatibility, which works but isn't what
  ESS prefers for new clients.
- A new login can't read older encrypted messages ("Unable to decrypt"), because
  ChatCraft has no key backup or device verification yet. That is already on the
  gap list.
