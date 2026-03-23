package com.example.bfclient;

public class BfClientException extends Exception {
    public BfClientException(String message) {
        super(message);
    }

    public BfClientException(String message, Throwable cause) {
        super(message, cause);
    }
}
