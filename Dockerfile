FROM rust:1.84 AS builder
WORKDIR /app
COPY . .
RUN cargo build --release 
RUN cargo install sea-orm-cli@1.1.0
RUN sea-orm-cli migrate -u mysql://mysql:NuzYOeJHHYqEVlBGEOsrOar19jPho3nvC5RFtTYwof093ijyNOizoM7bxfsbAR6c@62.72.16.65:3306/default
CMD ["./target/release/app"]