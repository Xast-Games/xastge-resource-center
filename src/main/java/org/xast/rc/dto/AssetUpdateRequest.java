package org.xast.rc.dto;

import java.util.List;

public record AssetUpdateRequest(
    String title,
    String description,
    List<String> tags
) {}
