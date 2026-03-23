package com.example.bfclient;

import java.io.BufferedReader;
import java.io.BufferedWriter;
import java.io.Closeable;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.net.Socket;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

public class BfClient implements Closeable {
    private Socket socket;
    private BufferedReader reader;
    private BufferedWriter writer;
    private long seq = 1;
    private boolean closed = false;

    public BfClient(String host, int port) throws IOException, BfClientException {
        connect(host, port);
    }

    public static BfClient connectTo(String host, int port) throws IOException, BfClientException {
        return new BfClient(host, port);
    }

    public synchronized void connect(String host, int port) throws IOException, BfClientException {
        if (socket != null && socket.isConnected() && !socket.isClosed()) {
            throw new BfClientException("client already connected");
        }
        socket = new Socket(host, port);
        socket.setTcpNoDelay(true);
        reader = new BufferedReader(new InputStreamReader(socket.getInputStream(), StandardCharsets.UTF_8));
        writer = new BufferedWriter(new OutputStreamWriter(socket.getOutputStream(), StandardCharsets.UTF_8));
        closed = false;
        seq = 1;
    }

    private synchronized Response send(String command) throws IOException, BfClientException {
        ensureConnected();
        String payload = seq + " " + command.trim() + "\n";
        writer.write(payload);
        writer.flush();

        String line = reader.readLine();
        if (line == null) {
            throw new BfClientException("server closed connection");
        }

        seq++;
        Response response = Response.parse(line);
        if (response.code != 0 || response.status != ResponseStatus.OK) {
            throw new BfClientException(response.message);
        }
        return response;
    }

    private void ensureConnected() throws BfClientException {
        if (socket == null || socket.isClosed()) {
            throw new BfClientException("not connected");
        }
    }

    public synchronized void create(String name, FilterKind kind) throws IOException, BfClientException {
        send("CREATE " + name + " " + kind.name());
    }

    public synchronized void create(String name, FilterKind kind, int bits, int k) throws IOException, BfClientException {
        send("CREATE " + name + " " + kind.name() + " " + bits + " " + k);
    }

    public synchronized void createScalable(String name, int bits, int k, int layerCapacity) throws IOException, BfClientException {
        send("CREATE " + name + " SCALABLE " + bits + " " + k + " " + layerCapacity);
    }

    public synchronized void use(String name) throws IOException, BfClientException {
        send("USE " + name);
    }

    public synchronized void add(String key) throws IOException, BfClientException {
        send("ADD " + key);
    }

    public synchronized boolean contains(String key) throws IOException, BfClientException {
        Response response = send("EXISTS " + key);
        return "maybe".equalsIgnoreCase(response.message);
    }

    public synchronized void remove(String key) throws IOException, BfClientException {
        send("REMOVE " + key);
    }

    public synchronized void clear() throws IOException, BfClientException {
        send("CLEAR");
    }

    public synchronized void drop(String name) throws IOException, BfClientException {
        send("DROP " + name);
    }

    public synchronized List<FilterInfo> list() throws IOException, BfClientException {
        Response response = send("LIST");
        if ("empty".equalsIgnoreCase(response.message.trim())) {
            return Collections.emptyList();
        }
        List<FilterInfo> out = new ArrayList<>();
        String[] records = response.message.split("\\|");
        for (String record : records) {
            if (record.trim().isEmpty()) {
                continue;
            }
            out.add(parseFilterInfo(record));
        }
        return out;
    }

    public synchronized String current() throws IOException, BfClientException {
        Response response = send("CURRENT");
        return response.message;
    }

    public synchronized String ping() throws IOException, BfClientException {
        Response response = send("PING");
        return response.message;
    }

    public synchronized void quit() throws IOException, BfClientException {
        if (socket == null || socket.isClosed()) {
            closed = true;
            return;
        }
        try {
            send("QUIT");
        } finally {
            close();
        }
    }

    @Override
    public synchronized void close() throws IOException {
        closed = true;
        if (reader != null) {
            reader.close();
        }
        if (writer != null) {
            writer.close();
        }
        if (socket != null && !socket.isClosed()) {
            socket.close();
        }
    }

    private FilterInfo parseFilterInfo(String record) throws BfClientException {
        String[] parts = record.split(";", 5);
        if (parts.length < 5) {
            throw new BfClientException("invalid list record: " + record);
        }

        String name = parts[0];
        FilterKind kind = FilterKind.fromString(parts[1]);
        long itemCount = parseLong(parts[2], "item count");
        long layerCount = parseLong(parts[3], "layer count");
        String details = parts[4];
        return new FilterInfo(name, kind, itemCount, layerCount, details);
    }

    private long parseLong(String value, String label) throws BfClientException {
        try {
            return Long.parseLong(value.trim());
        } catch (NumberFormatException ex) {
            throw new BfClientException("invalid " + label + ": " + value, ex);
        }
    }

    private static final class Response {
        private final long seq;
        private final ResponseStatus status;
        private final int code;
        private final String message;

        private Response(long seq, ResponseStatus status, int code, String message) {
            this.seq = seq;
            this.status = status;
            this.code = code;
            this.message = message;
        }

        private static Response parse(String line) throws BfClientException {
            String[] parts = line.trim().split(" ", 4);
            if (parts.length < 4) {
                throw new BfClientException("invalid response line: " + line);
            }
            long seq;
            int code;
            try {
                seq = Long.parseLong(parts[0]);
            } catch (NumberFormatException ex) {
                throw new BfClientException("invalid response sequence: " + parts[0], ex);
            }

            ResponseStatus status = ResponseStatus.fromToken(parts[1]);
            try {
                code = Integer.parseInt(parts[2]);
            } catch (NumberFormatException ex) {
                throw new BfClientException("invalid response code: " + parts[2], ex);
            }

            String message = parts[3];
            return new Response(seq, status, code, message);
        }
    }

    private enum ResponseStatus {
        OK,
        ERR;

        private static ResponseStatus fromToken(String token) throws BfClientException {
            switch (token) {
                case "OK":
                    return OK;
                case "ERR":
                    return ERR;
                default:
                    throw new BfClientException("invalid response status: " + token);
            }
        }
    }
}
