#!/bin/sh
set -x  # Enable command trace for logging

echo "Listing contents of /data before init:"
ls -la /data || echo "Failed ls /data"

echo "Listing contents of /data/ipfs before init:"
ls -la /data/ipfs || echo "/data/ipfs does not exist"

# Check if a valid IPFS repo exists by trying to get config
if ! ipfs config show > /dev/null 2>&1; then
    echo "No valid IPFS repo found, running ipfs init..."
    ipfs init || echo "ipfs init failed with code $?"
else
    echo "Valid IPFS repo found, skipping init."
fi

echo "Running config script..."
/usr/local/bin/config.sh

echo "Starting IPFS daemon..."
exec ipfs daemon --migrate=true --enable-pubsub-experiment
