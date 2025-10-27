FROM node:18-alpine

WORKDIR /app

COPY package*.json ./
RUN npm install

COPY . .

# Create contracts directory and move Solidity files
RUN mkdir -p contracts
RUN mv *.sol contracts/ 2>/dev/null || true

EXPOSE 8545

CMD ["npm", "run", "node"]