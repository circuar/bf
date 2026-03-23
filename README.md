# Bloom Filter Service System

## Layout
- Rust:
  - `bf-server`: single-threaded TCP server
  - `bf-cli`: interactive command-line client
  - `bf-core`: Bloom filter implementations
  - `bf-protocol`: text protocol parser/formatter
- Java:
  - `java-api`: client API for programmatic access

## Protocol
Request:
`SEQ COMMAND ARG1 ARG2 ...`

Response:
`SEQ OK CODE MESSAGE`
`SEQ ERR CODE MESSAGE`

## Server commands
- `CREATE name KIND [bits] [k] [layer_capacity]`
- `USE name`
- `ADD key`
- `EXISTS key`
- `REMOVE key`
- `CLEAR`
- `DROP name`
- `LIST`
- `CURRENT`
- `PING`
- `QUIT`

## Java API example
```java
BfClient client = new BfClient("127.0.0.1", 7878);
client.create("mybf", FilterKind.BASIC);
client.use("mybf");
client.add("hello");
boolean maybe = client.contains("hello");
client.close();
```
