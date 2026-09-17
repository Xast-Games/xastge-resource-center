package org.xast.rc.entity;

public record AssetReport(
    long assetId,
    long reporterId,
    String reason,
    String message
) {}
