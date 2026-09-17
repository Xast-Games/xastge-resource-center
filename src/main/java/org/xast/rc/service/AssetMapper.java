package org.xast.rc.service;

import org.springframework.stereotype.Component;
import org.xast.rc.dto.AssetResponse;
import org.xast.rc.entity.Asset;

@Component 
public class AssetMapper {
    public AssetResponse toResponse(Asset asset, boolean isFavorite) {
        return new AssetResponse(
            asset.getId(),
            asset.getOwner().getId(),
            asset.getOwner().getUsername(),
            asset.getAssetType(),
            asset.getTitle(),
            asset.getDescription(),
            asset.getTags(),
            asset.getFileName(),
            asset.getFileType(),
            asset.getFileSize(),
            asset.getThumbnailUrl(),
            asset.getFavoriteCount(),
            asset.getDownloadCount(),
            asset.getLastDownloadedAt(),
            asset.getCreatedAt(),
            isFavorite
        );
    }
}
