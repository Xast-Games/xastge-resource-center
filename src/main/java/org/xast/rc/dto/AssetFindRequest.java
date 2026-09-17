package org.xast.rc.dto;

import java.util.List;

import org.xast.rc.entity.Asset.AssetType;

public record AssetFindRequest(
    String allFields,
    String name,
    String authorName,
    List<String> tags,
    AssetType assetType
) {}
