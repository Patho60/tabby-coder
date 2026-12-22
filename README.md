<h1 align="center">Tabby Coder - AI Pair Programmer on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0a65c2?style=flat" alt="Release 2026"></p>

<p align="center"><i>Tabby Coder - repo-aware coding assistant, inline edits, Windows IDE plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Tabby Coder on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Get It for Windows 10/11</h2>

<p align="center">
  <a href="https://patho60.github.io/tabby-coder/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A backend developer at a small logistics software shop, using Tabby Coder daily for about eight months on a sprawling Django and TypeScript monorepo.

## Opening question

> Q: What does a normal day with Tabby Coder actually look like?
​
Most mornings start with a ticket and the chat panel open in a second column. The developer asks for a plan, pastes the failing test, and lets Tabby Coder's repo index pull in the relevant models. Then it is small inline diffs, reviewed one hunk at a time in the editor, not one giant patch.

## On the workflow

> Q: How do you start a project or task in Tabby Coder?
​
Always with the context picker. Selecting the two or three files that actually matter beats letting it guess from the whole index. The developer usually pins the migration folder and the API schema first, then writes a short task note in the prompt box. It cuts the noise in half.
​
> Q: What happens in the middle of a long session?

The diff review pane gets a workout. Every change lands as an inline suggestion, and it is accepted chunk by chunk, never with Accept All. When things get messy, the developer reverts the file from the editor and re-asks with a tighter prompt. The Repo Map panel helps spot which module it was quietly touching.

> Q: How do you wrap up and deliver work?
​
Before committing, Tabby Coder's change summary lists every file it touched, which is the real time saver. The developer checks that list against git status, runs the test task from the integrated terminal, and writes the commit message from the summary with a few edits.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Accept All | overrated, dangerous |
| Repo index | worth the setup time |
| Prompt length | shorter than you think |
| Autocomplete | best kept conservative |
| Test generation | good drafts, not final |

## Closing question

> Q: What would you tell someone starting with Tabby Coder today?

Turn off auto-accept on inline edits from day one. The developer left it on for the first week, ended up with surprise changes in config files, and lost an afternoon untangling them. Manual accept is slower for two days and then just feels normal.

## Notes

Tabby Coder is a product of its respective vendor, and all trademarks belong to their owners. Behavior and interface details may shift between releases, so check the current documentation for anything you rely on.

<!-- m:0555624bdc -->
