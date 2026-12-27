<h1 align="center">Pureftpd Windows - Native FTP Server Daemon on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-f59e0b?style=flat&labelColor=24292e" alt="Version 2026"></p>

<p align="center"><i>Pureftpd Windows, FTP server, Windows service, file transfer, secure FTP</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Pureftpd Windows on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Open the Setup Guide</h2>

<p align="center">
  <a href="https://nairzhen198.github.io/pureftpd-windows/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A freelance video editor who has run a small post-production studio for eight years and moved to Pureftpd Windows four years ago to serve client review files and archive masters from a single Windows box.

## Opening question

> Q: What does a normal day with Pureftpd Windows actually look like for you?

It is quiet, which is the point. The daemon runs as a Windows service and I barely touch it. I check the log pane in the manager most mornings, confirm the virtual users I created are still active, and let clients pull their cuts over FTPS. Transfers just happen while I edit.

## On the workflow
​
> Q: How do you start a new client share in Pureftpd Windows?

I create a virtual user in the manager, point its home directory at the client folder, and set a quota in the user settings so nobody fills the disk. Then I add the path to the allowed list in the config file. Five minutes, no Windows accounts involved.

> Q: What does the middle of a working session look like?

Mid-session it is all about watching transfers. I keep the live connection list open to see who is uploading and at what speed, and I throttle a single session if someone is saturating the uplink. The bandwidth limits per user in the config handle most of that automatically.
​
> Q: How do you wrap up and hand files over?

When a job ends I zip the masters, drop them in the delivery folder, and let the client pull them over FTPS. I set an expiry on the virtual user so the login dies after a week, then I check the transfer log to confirm the download completed before I delete anything.

## Hot takes

| Topic | Hot take |
| --- | --- |
| FTPS | non-negotiable, plain FTP is over |
| Virtual users | worth learning early |
| Quotas | set them before the first upload |
| Passive ports | best kept as a narrow range |
| Log verbosity | overrated once things work |

## Closing question

> Q: What would you tell someone starting with Pureftpd Windows today?

Turn on FTPS with a proper certificate from day one, before you create a single user. Retrofitting TLS later means touching every client and every saved connection. Also pin your passive port range in the config early, because firewall rules are easier to write once than to debug later.

## Notes

Pureftpd Windows is a Windows port of the Pure-FTPd daemon. Pure-FTPd is the original open source project by its respective authors. Windows is a trademark of Microsoft Corporation. This page is an independent write-up and is not affiliated with either project.

<!-- m:115e8c4849 -->

