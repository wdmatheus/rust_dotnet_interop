FROM --platform=$BUILDPLATFORM mcr.microsoft.com/dotnet/runtime:10.0-noble-chiseled AS runtime

FROM --platform=$BUILDPLATFORM mcr.microsoft.com/dotnet/sdk:10.0-noble AS sdk

# Build stage
FROM sdk AS build

ARG TARGETARCH

WORKDIR /build

COPY TestSharedObject.sln ./
COPY src/TestSharedObject.ConsoleApp/TestSharedObject.ConsoleApp.csproj ./src/TestSharedObject.ConsoleApp/

RUN dotnet restore -r linux-$TARGETARCH TestSharedObject.sln

COPY src/ ./src/

# Publish stage
FROM build AS publish
WORKDIR /build/src/TestSharedObject.ConsoleApp
RUN dotnet publish -c Release -r linux-$TARGETARCH --self-contained -o /app/publish


# Final stage/image
FROM runtime AS final
WORKDIR /app

COPY --from=publish /app/publish .

ENTRYPOINT ["./TestSharedObject.ConsoleApp"]

