<h1 align="center">Mcp Inspector - MCP Server Debugging Utility for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-8957e5?style=flat&labelColor=24292e" alt="Release 2026"></p>

<p align="center"><i>Mcp Inspector - MCP debugging, tool discovery, server inspection, Windows utility</i></p>

<p align="center"><img src="./assets/cover.png" alt="Mcp Inspector on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Get It for Windows 10/11</h2>

<p align="center">
  <a href="https://alekseevgrigory.github.io/mcp-inspector/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A backend engineer at a small integrations studio who builds and maintains MCP servers for internal clients. They have used Mcp Inspector for about eight months, mostly to check what their servers actually expose before wiring them into agents.

## Opening question

> Q: How does Mcp Inspector fit into your day to day?

Honestly, it is the first thing I open after a server build. The connection log shows me each server as it attaches, and the Tools and Resources panes right next to it list what it actually exposes. Nine times out of ten something I thought I registered is missing or misnamed.

## On the workflow

> Q: How do you start a new project in Mcp Inspector?

I add every server as a connection profile and keep them in a folder per client. Launching the whole group at once means I see them attach in parallel, and anything that stalls shows up in the connection log before I touch a single schema.

> Q: What does the middle of a session look like?
​
Mostly the request tester. I pick a tool, paste a JSON payload, and fire it from the Request panel while the response lands in the Log pane. When a schema is wrong, the inspector points at the exact field instead of just throwing a generic error back at me.

> Q: How do you wrap up and hand things over?

I export the inspection report as JSON and attach it to the ticket, so whoever picks it up sees the tool list and the raw schemas. If a server is about to go live, I run a last pass of sample requests and save the log next to it.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Auto reconnect | best kept at defaults |
| Raw JSON view | worth learning early |
| Schema editing | overrated for debugging |
| Sample payloads | underused by most people |
| Report exports | keep them small |

## Closing question

> Q: What would you tell someone starting with Mcp Inspector today?
​
Pin your connection profiles to a project folder from the first session. I spent weeks re-adding servers by hand, and once the profiles lived next to the code, everything opened in one click. Turn on verbose connection logging as well, it costs nothing while you are still learning.

## Notes

Mcp Inspector is an independent tool for working with the Model Context Protocol. MCP is an open specification maintained by its respective authors and vendors. Product names and Windows are trademarks of their respective owners.

<!-- m:4d1a92d6d7 -->
