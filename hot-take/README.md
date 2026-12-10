# HOT-TAKE
Host Object Triage - Triage, Acquire, Key indicators, Exploitability (HOT-TAKE) is a tool designed by radnerd-42 providing automated triage, mapping out metadata for core files and directories, including creation, access and modification times, paths, hashes, magic bytes, etc., and outputting the data to the terminal, or to files for use with other tools. 

For comments, questions, critiques, or issues, refer to https://github.com/radnerd-42/blue_team_tools/issues

[source](source/) provides source code for HOT-TAKE. Functions have been built into relative mod files, which can be incorporated more easily into other projects.

[hot-take](hot-take): pre-compiled x86_64 Linux binary (v0.1.0)

## Usage

```bash
./hot-take -i <file or directory path for triage> -o <output file with extnesion> -v <output to terminal too>
```

***Note: HOT-TAKE is functioning at its most basic level right now. Updates will come as able to add features, and issues or errors will be addressed as soon as possible when identified by the authors, and submitted by users. This tool is intended to automated triage, and support anomaly detection. You are responsible for validating any information provided by this tool, and ensure relevant policies, regulations, and laws are followed in your work. The authors take no responsibility for issues or incidents when using this tool. The author will work to ensure functionality of the tool, but provides no guarantee, warranty, or other assurances.***

Licensed under the [Apache License 2.0](LICENSE).   
