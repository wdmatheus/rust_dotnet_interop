# Build stage
FROM --platform=linux/arm64 mcr.microsoft.com/dotnet/sdk:10.0-noble AS build
WORKDIR /src

# Copy solution and project files
COPY TestSharedObject.sln ./
COPY src/TestSharedObject.ConsoleApp/TestSharedObject.ConsoleApp.csproj ./src/TestSharedObject.ConsoleApp/

# Restore dependencies
RUN dotnet restore TestSharedObject.sln

# Copy source code and native libraries
COPY src/ ./src/

# Build the application
RUN dotnet build TestSharedObject.sln -c Release --no-restore

# Publish stage
FROM build AS publish
WORKDIR /src/src/TestSharedObject.ConsoleApp
RUN dotnet publish -c Release -o /app/publish --no-build

# Runtime stage
FROM --platform=linux/arm64 mcr.microsoft.com/dotnet/runtime:10.0-noble AS runtime
WORKDIR /app

# Copy published application
COPY --from=publish /app/publish .

# Set library path to include current directory
ENV LD_LIBRARY_PATH=/app:$LD_LIBRARY_PATH

# Ensure the native library has execution permissions
RUN chmod +x /app/libbase64_utils.so 2>/dev/null || true

ENTRYPOINT ["./TestSharedObject.ConsoleApp"]

