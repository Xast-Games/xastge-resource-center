package org.xast.rc.controller;

import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;
import org.xast.rc.service.AssetService;

import lombok.RequiredArgsConstructor;

@RequiredArgsConstructor 
@RestController
@RequestMapping("/asset")
public class AssetController {
    private final AssetService assetService;

    // public 
}
