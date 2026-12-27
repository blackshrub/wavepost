#!/bin/sh
# Starts real queue servers in Docker, lets the gateway send events to each and says how long that took:
#   scripts/try-queues.sh [TEST PROGRAM]
# Without a test program it builds one. The servers listen on this computer only and are gone afterwards.
set -eu
cd "$(dirname "$0")/.."
names="wavepost-try-rabbit wavepost-try-nats wavepost-try-sqs wavepost-try-kafka"
clean() { docker rm -f $names >/dev/null 2>&1 || true; }
trap clean EXIT INT TERM
clean

run() { name=$1; shift; docker run -d --rm --name "wavepost-try-$name" "$@" >/dev/null; }
run rabbit -p 127.0.0.1:25672:5672 -e RABBITMQ_DEFAULT_USER=shop -e RABBITMQ_DEFAULT_PASS=p/w@d rabbitmq:4-alpine &
run nats -p 127.0.0.1:24222:4222 nats:2-alpine --jetstream --user shop --pass p/w@d &
run sqs -p 127.0.0.1:29324:9324 softwaremill/elasticmq-native &
run kafka -p 127.0.0.1:29092:29092 -e KAFKA_NODE_ID=1 -e KAFKA_PROCESS_ROLES=broker,controller \
    -e KAFKA_LISTENERS=PLAINTEXT://:29092,CONTROLLER://:9093 -e KAFKA_ADVERTISED_LISTENERS=PLAINTEXT://127.0.0.1:29092 \
    -e KAFKA_CONTROLLER_LISTENER_NAMES=CONTROLLER -e KAFKA_CONTROLLER_QUORUM_VOTERS=1@localhost:9093 \
    -e KAFKA_LISTENER_SECURITY_PROTOCOL_MAP=CONTROLLER:PLAINTEXT,PLAINTEXT:PLAINTEXT \
    -e KAFKA_OFFSETS_TOPIC_REPLICATION_FACTOR=1 apache/kafka &
wait

ready() {
    for _ in $(seq 60); do
        docker logs "wavepost-try-$1" 2>&1 | grep -q "$2" && return
        sleep 1
    done
    echo "$1 did not start"
    exit 1
}
ready rabbit "Server startup complete"
ready kafka "Kafka Server started"

WAVEPOST_TEST_QUEUES="amqp://shop:p/w@d@127.0.0.1:25672/?queue=orders
nats://shop:p/w@d@127.0.0.1:24222/
sqs+http://KEY:SECRET@127.0.0.1:29324/000000000000/orders
kafka://127.0.0.1:29092/sales"
export WAVEPOST_TEST_QUEUES
if [ "${1:-}" ]; then "$1" real_queue_servers --ignored --nocapture; else cargo test --test it real_queue_servers -- --ignored --nocapture; fi
