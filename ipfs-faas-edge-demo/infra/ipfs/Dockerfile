FROM ipfs/kubo:latest

# Expose IPFS ports
EXPOSE 4001 5001

# Copy configuration script
COPY config.sh /usr/local/bin/config.sh
RUN chmod +x /usr/local/bin/config.sh

# # Initialize IPFS and apply configuration
# # RUN /usr/local/bin/config.sh

# CMD ["ipfs", "daemon", "--migrate=true", "--enable-pubsub-experiment"]

COPY entrypoint.sh /usr/local/bin/entrypoint.sh
RUN chmod +x /usr/local/bin/entrypoint.sh

ENTRYPOINT ["/usr/local/bin/entrypoint.sh"]
CMD []
