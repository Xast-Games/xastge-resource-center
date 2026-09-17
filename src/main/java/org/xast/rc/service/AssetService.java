package org.xast.rc.service;

import java.util.List;

import org.springframework.stereotype.Service;
import org.xast.rc.dto.AssetResponse;
import org.xast.rc.repository.AssetRepository;

import lombok.RequiredArgsConstructor;

@Service 
@RequiredArgsConstructor 
public class AssetService {
    private final AssetRepository repository;
    private final AssetMapper mapper;

    public List<AssetResponse> findAll() {
        return repository.findAll()
            .stream()
            .map(asset -> mapper.toResponse(asset, false))
            .toList();
    }
}
