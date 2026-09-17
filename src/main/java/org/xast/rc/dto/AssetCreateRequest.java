package org.xast.rc.dto;

import java.util.List;

import org.xast.rc.entity.Asset.AssetType;

import jakarta.validation.constraints.NotBlank;
import jakarta.validation.constraints.NotNull;

public record AssetCreateRequest(
    @NotNull
    AssetType assetType,
    
    @NotBlank
    String description,
    List<String> tags
) {}
