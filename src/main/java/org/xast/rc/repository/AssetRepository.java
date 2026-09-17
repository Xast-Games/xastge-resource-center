package org.xast.rc.repository;

import java.util.UUID;

import org.springframework.data.jpa.repository.JpaRepository;
import org.xast.rc.entity.Asset;

public interface AssetRepository extends JpaRepository<Asset, UUID> {
}
