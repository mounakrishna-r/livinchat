# Build stage
FROM node:20-alpine AS build
WORKDIR /app

# Install dependencies
COPY package.json tsconfig.json vite.config.ts tailwind.config.js ./
COPY src ./src
COPY index.html ./

ARG VITE_SERVER_URL
ENV VITE_SERVER_URL=${VITE_SERVER_URL}
RUN npm install
RUN npm run build

# Serve with nginx
FROM nginx:1.25-alpine AS runtime
WORKDIR /usr/share/nginx/html
COPY --from=build /app/dist .
EXPOSE 80
CMD ["nginx", "-g", "daemon off;"]
