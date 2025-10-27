# FROM golang:1.21-alpine AS builder

# WORKDIR /app
# COPY go.mod go.sum ./
# RUN go mod download

# COPY . .
# RUN go build -o worker .

# FROM alpine:latest
# RUN apk --no-cache add ca-certificates curl
# WORKDIR /root/

# # Install WasmEdge (simplified for demo)
# RUN curl -sSf https://raw.githubusercontent.com/WasmEdge/WasmEdge/master/utils/install.sh | bash -s -- -v 0.13.5
# ENV PATH="/root/.wasmedge/bin:${PATH}"

# COPY --from=builder /app/worker .

# CMD ["./worker"]

FROM golang:1.21-alpine AS builder

WORKDIR /app
COPY go.mod go.sum ./
RUN go mod download

COPY . .
RUN go build -o worker .

FROM alpine:latest
RUN apk --no-cache add ca-certificates curl bash git python3 py3-pip coreutils libc6-compat
WORKDIR /root/

RUN curl -sSf https://raw.githubusercontent.com/WasmEdge/WasmEdge/master/utils/install.sh | bash -s -- -v 0.14.1
ENV PATH="/root/.wasmedge/bin:${PATH}"

COPY --from=builder /app/worker .

CMD ["./worker"]
