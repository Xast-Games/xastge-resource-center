package org.xast.rc.error;

import java.util.UUID;

public class AssetNotFoundException extends RuntimeException {

    public AssetNotFoundException(UUID assetId) {
        super("Asset with id "+assetId+" was not found");
    }
}
