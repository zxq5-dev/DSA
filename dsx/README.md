DSX is a collection of higher‑level tools that orchestrate the DSA ecosystem.  
While **DSA** supplies the core emulator, compiler, assembler and runtime, DSX provides:

* **dsx-client** – A package manager that interacts with servers, managing packages and DSA repositories on the local machine
* **dsx-server** – A lightweight package repository server that hosts DSX packages, enabling sharing and version control across teams, with CI/CD configured out‑of‑the‑box.
* **dsx-common** - A set of common utilities between dsx-client and dsx-server, including the build system itself

Together, these tools streamline development workflows, automate builds, and manage the distribution of DSA components within an organization.
