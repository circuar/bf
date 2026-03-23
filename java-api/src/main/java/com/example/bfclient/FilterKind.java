package com.example.bfclient;

public enum FilterKind {
    BASIC,
    COUNTING,
    SCALABLE;

    public static FilterKind fromString(String value) throws BfClientException {
        if (value == null) {
            throw new BfClientException("filter kind is null");
        }
        switch (value.trim().toUpperCase()) {
            case "BASIC":
                return BASIC;
            case "COUNTING":
                return COUNTING;
            case "SCALABLE":
                return SCALABLE;
            default:
                throw new BfClientException("unsupported filter kind: " + value);
        }
    }
}
