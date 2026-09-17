package org.xast.rc.dto;

import java.time.Instant;
import java.util.List;
import java.util.UUID;

import org.xast.rc.entity.Asset.AssetType;

public record AssetResponse(
    UUID id,
    UUID ownerId,
    String authorName,
    AssetType assetType,
    String title,
    String description,
    List<String> tags,
    String fileName,
    String fileType,
    long fileSize,
    String thumbnailUrl,
    int favoriteCount,
    int downloadCount,
    Instant lastDownloadedAt,
    Instant createdAt,
    boolean isFavorite
) {}
