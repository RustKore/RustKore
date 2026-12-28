<p align="center">
  <a href="https://rustkore.dev">
    <img src=".github/readme/rustkore.svg" width="72" alt="">
  </a>
</p>

<h1 align="center">RustKore</h1>

<p align="center"><strong>An independent Ragnarok Online automation client, being developed in Rust.</strong></p>

<p align="center">
  <a href="https://rustkore.dev/roadmap.html"><img src=".github/readme/status.svg" height="28" alt="In development · Foundation"></a>
</p>

<p align="center">
  <a href="https://rustkore.dev">Website</a> ·
  <a href="#automation">Automation</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="#get-involved">Community</a>
</p>

---

RustKore is designed to let players configure, automate, and supervise in-game routines in authorized Ragnarok Online environments.

Taking [OpenKore](https://github.com/OpenKore/openkore) as a functional reference, it pursues comparable or greater capabilities through its own architecture, with an emphasis on reliability, configurability, and resource efficiency.

**No functional client is available yet.**

---

### Automation

The MVP is centered on a configurable, autonomous hunting and resupply cycle.

<p align="center">
  <img src=".github/readme/automation-cycle.svg" width="760" alt="Hunt and collect loot, recover, resupply, return to hunting, and repeat.">
</p>

<table>
  <tr>
    <td width="50%" valign="top">
      <br>
      <img src=".github/readme/combat.svg" width="26" alt=""><br>
      <strong>Combat</strong><br>
      Target selection, attacks, and skill usage.
      <br><br>
    </td>
    <td width="50%" valign="top">
      <br>
      <img src=".github/readme/navigation.svg" width="26" alt=""><br>
      <strong>Navigation</strong><br>
      Pathfinding, local movement, and inter-map travel.
      <br><br>
    </td>
  </tr>
  <tr>
    <td valign="top">
      <br>
      <img src=".github/readme/logistics.svg" width="26" alt=""><br>
      <strong>Character &amp; logistics</strong><br>
      Loot, inventory, equipment, recovery, NPC interactions, storage, and commerce.
      <br><br>
    </td>
    <td valign="top">
      <br>
      <img src=".github/readme/control.svg" width="26" alt=""><br>
      <strong>Automation &amp; control</strong><br>
      User-defined policies, session monitoring, manual intervention, pause, resume, and stop.
      <br><br>
    </td>
  </tr>
</table>

---

### Architecture

RustKore follows an independent architecture, separating network and protocol handling, session state, decision-making, and gameplay operations from presentation.

Correctness and resource efficiency are evaluated through reproducible testing.

<table>
  <tr>
    <td align="center" width="33%" valign="top">
      <br>
      <img src=".github/readme/terminal.svg" width="32" alt=""><br>
      <strong>Headless core</strong><br>
      Command-line interface (CLI)
      <br><br>
    </td>
    <td align="center" width="33%" valign="top">
      <br>
      <img src=".github/readme/yaml.svg" width="32" alt=""><br>
      <strong>Native configuration</strong><br>
      YAML
      <br><br>
    </td>
    <td align="center" width="33%" valign="top">
      <br>
      <img src=".github/readme/platforms.svg" width="32" alt=""><br>
      <strong>Cross-platform targets</strong><br>
      Windows · Linux · macOS
      <br><br>
    </td>
  </tr>
</table>

[Explore the architecture](https://rustkore.dev/architecture.html) · [Technical specifications](docs/architecture.md)

---

### Roadmap

| Milestone | Objective | Status |
| --- | --- | --- |
| **Foundation** | Architecture and engineering foundations | ![In progress](.github/readme/in-progress.svg) |
| **Prototype** | Connection, navigation, and autonomous combat | ![Planned](.github/readme/planned.svg) |
| **Alpha** | Configurable local hunting routine | ![Planned](.github/readme/planned.svg) |
| **MVP** | Complete hunting and resupply cycle | ![Planned](.github/readme/planned.svg) |

Beyond the MVP, the project plans broader gameplay coverage, programmable automation, external extensions, and a [desktop interface](docs/desktop.md).

[Live roadmap](https://rustkore.dev/roadmap.html) · [Functional catalog](docs/feature-roadmap.md)

---

### Get involved

Follow the project's direction, decisions, and available work through its development platform.

Use [GitHub Issues](https://github.com/RustKore/RustKore/issues) for repository feedback.

<table>
  <tr>
    <td width="33%" valign="top">
      <br>
      <img src=".github/readme/roadmap.svg" width="26" alt=""><br>
      <strong><a href="https://rustkore.dev">Project platform</a></strong><br>
      Progress and milestones
      <br><br>
    </td>
    <td width="33%" valign="top">
      <br>
      <img src=".github/readme/book.svg" width="26" alt=""><br>
      <strong><a href="docs/README.md">Documentation</a></strong><br>
      Technical references
      <br><br>
    </td>
    <td width="33%" valign="top">
      <br>
      <img src=".github/readme/community.svg" width="26" alt=""><br>
      <strong><a href="https://rustkore.dev/#get-started">Contribute</a></strong><br>
      Join the development
      <br><br>
    </td>
  </tr>
</table>

---

The project's license has not yet been finalized. RustKore is independent of OpenKore and is not an official OpenKore release.
