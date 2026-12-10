# blue_team_tools
A collection of tools to automate blue team tasks: file triage, process and network analysis, system baselining, and more. I hope to keep growing each tool, and the overall collection.

## Tools

### [HOT-TAKE](hot-take/): A tool for basic file triage and baselining *nix systems. This tool will collect metadata for files and directories it's targeted at, including dates, size, hashes, and output it to CSV or JSON files. These can be used to baseline a system, or to help identify anomalies in the file system. This will lead to a Windows version in the future. The goal is to include some remote capabilities, e.g. running it from a jumpbox, saving the output file to a network storage, etc. (Last update: 9DEC26)

## Roadmap

- **HOT-TAKE-W** — Windows version of HOT-TAKE
- **Process triage** — baseline, highlight anomalies
- **User triage** — detect new accounts, anomalies
- **Network triage** — document ports, connections, devices
- **Remote execution** — run from a jumpbox, save to central storage
- **AI integration** — API access with recommended prompts (TBD)
