package com.example.bfclient;

public final class FilterInfo {
    private final String name;
    private final FilterKind kind;
    private final long itemCount;
    private final long layerCount;
    private final String details;

    public FilterInfo(String name, FilterKind kind, long itemCount, long layerCount, String details) {
        this.name = name;
        this.kind = kind;
        this.itemCount = itemCount;
        this.layerCount = layerCount;
        this.details = details;
    }

    public String getName() {
        return name;
    }

    public FilterKind getKind() {
        return kind;
    }

    public long getItemCount() {
        return itemCount;
    }

    public long getLayerCount() {
        return layerCount;
    }

    public String getDetails() {
        return details;
    }

    @Override
    public String toString() {
        return "FilterInfo{" +
                "name='" + name + '\'' +
                ", kind=" + kind +
                ", itemCount=" + itemCount +
                ", layerCount=" + layerCount +
                ", details='" + details + '\'' +
                '}';
    }
}
