# Connecting Honeycomb devices from different locations (preview)

## Important limitation

This preview connects devices directly over TCP. It does **not** include a rendezvous service, automatic NAT traversal, or a relay. An invitation code proves that both sides know the same temporary secret; it does not make either computer reachable over the internet.

A direct connection between different homes generally requires the receiving computer to have a reachable public IPv4 address or hostname and router port forwarding. Some internet providers use carrier-grade NAT (CGNAT), which prevents customers from forwarding inbound connections. This preview cannot work around CGNAT.

## Pairing

1. On the computer that will receive the connection, open Honeycomb → My Space → My devices.
2. Create an invitation code and send it privately to the other person.
3. Leave the local listening address at `0.0.0.0:45820`, then choose **Start waiting for friend**.
4. On the joining computer, paste the code into **Friend's invitation code**.
5. Enter the host's public IP address or DNS hostname followed by `:45820` in **Friend's PUBLIC internet address**. Do not put the invitation code in this field.
6. Choose **Connect to friend's Honeycomb**.

The host's public address is not its Windows private LAN address. Addresses such as `192.168.x.x`, `10.x.x.x`, and `172.16.x.x` are normally private and are not reachable from another home.

## Router and firewall requirements

For pairing, the host's router must forward **TCP 45820** to the host computer's LAN address on port 45820. Windows Firewall must allow the Honeycomb app or this inbound TCP port on the network profile in use.

For a later backup transfer, the computer receiving the backup must separately be reachable on **TCP 45821**, forwarded to that computer's LAN address on port 45821. The sender must enter that receiver's reachable address with `:45821`.

Use a reserved/static LAN address for each computer so router forwarding does not point at the wrong device after a restart. Router menus differ by manufacturer; do not expose unrelated ports.

## Security and reliability

- Only share invitation codes privately. They are temporary pairing secrets, not account passwords.
- Do not share either device's private passphrase.
- Opening inbound ports exposes a service to the internet. Only do this if you understand your router and firewall settings, and remove the forwarding rules when you are finished testing.
- This prototype has not had an independent security audit. Do not use it as the only copy of important data.
- If the ISP uses CGNAT, the router has no public IPv4 address, or the network blocks inbound connections, direct pairing will fail even with the correct code and address.

## What is needed for an easy, reliable cross-location experience

Honeycomb needs a separately deployable rendezvous and encrypted relay service, or a thoroughly tested NAT-traversal implementation with relay fallback. A relay can be self-hosted by the user or a trusted community member to preserve the project's no-central-cloud goal. Until that exists and is tested, this preview should be described as direct-connect only—not as plug-and-play internet pairing.
