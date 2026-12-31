# 3.12: newest Python with prebuilt python-olm (E2EE) wheels
FROM python:3.12-slim
WORKDIR /app
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt
COPY maubot.yaml base-config.yaml ./
COPY bring_bridge bring_bridge
COPY web web
RUN useradd --uid 1000 bridge && mkdir /data && chown bridge /data
USER bridge
VOLUME /data
EXPOSE 8080
CMD ["python", "-m", "maubot.standalone", "-c", "/data/config.yaml"]
