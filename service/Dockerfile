# Build service/build first with ./build.sh. Runtime contains no source secrets.
FROM node:24-bookworm-slim
RUN npm install --global workerd@1.20261217.1
WORKDIR /app
COPY --chown=node:node build/ ./build/
COPY --chown=node:node run-local.sh workerd.capnp ./
USER node
ENV GUARDFOLD_PRIVATE_NETWORK_LISTEN=1 GUARDFOLD_LISTEN=0.0.0.0:8787 GUARDFOLD_API_TOKEN_FILE=/run/secrets/guardfold-token
EXPOSE 8787
ENTRYPOINT ["sh","/app/run-local.sh"]
