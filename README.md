# SIMPLE **HTTP SERVER** WRITTEN IN RUST

I wrote a single-threaded **HTTP SERVER** on rust. \
This project is meant for learning the rust programming language.

## WHAT IT CAN DO

For now, it can only read **_GET_** method with no paths. \

- READ THE REQUEST HEADER BYTES AND PARSE
- SEND A TEXT IN HTTP RESPONSE

## RUN THE PROJECT

First, clone the repository

```
 https://github.com/13tristan/http-server-rust
```

Go to the path where you cloned the repository

```
cd / <path> / http-server-rust
```

Run the project

```
cargo run
```

And then open your browser and go to **<http://localhost:80>** \
 You should see the response from the server saying
**`Hello from Server!`**
