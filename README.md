# nmp
Network Messaging Protocol
A tool to relay MQTT messages as desktop push notifications for linux.

## How to use
It is highly reccomended to use the docker container at https://hub.docker.com/r/angrypig555/nmp for the best experience.
You can also run the server on bare metal, tho you will have to write the service yourself

You can use the provided service file which you can edit so it fits your needs to run the client in the background.
The client is designed to use notify-send which works on KDE and GNOME

> [!IMPORTANT]
> You need to generate the API key using the `nmp_generate_key` binary. Making up a password yourself is highly not reccomended


## Environment Variables:
### Client
- `NMP_KEY` - API Key

### Server
- `NMP_KEY` - API Key (reccomended to use docker secrets)
- `NMP_MSG_TITLE` - Title for the notification
- `NMP_MSG` - Description for the notification
- `NMP_MQTT_BROKER_IP` - IP address of the MQTT broker
- `NMP_MQTT_BROKER_USER` - Username for the MQTT broker
- `NMP_MQTT_BROKER_PASSWORD` - Password for the MQTT broker (reccomended to use docker secrets)
- `NMP_MQTT_EVENT` - MQTT topic to subscribe to

## Example Docker Compose file
> [!TIP]
> Due to the amount of environment variables, it is reccomended to load a .env file from docker
```yaml
services:
  nmp:
    image: angrypig555/nmp
    ports:
      - "9451:9451"
    restart: unless-stopped
```