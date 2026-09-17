package org.xast.rc.entity;

import java.time.Instant;
import java.util.ArrayList;
import java.util.List;
import java.util.UUID;
import org.hibernate.annotations.UuidGenerator;
import org.springframework.data.annotation.CreatedDate;
import org.springframework.data.annotation.LastModifiedDate;

import jakarta.persistence.*;
import lombok.AccessLevel;
import lombok.Getter;
import lombok.NoArgsConstructor;
import lombok.Setter;

@Entity
@Table(name = "assets")
@Getter 
@Setter
@NoArgsConstructor
public class Asset {

    @Id
    @GeneratedValue 
    @UuidGenerator 
    @Setter(value = AccessLevel.NONE)
    private UUID id;

    @ManyToOne(fetch = FetchType.LAZY)
    @JoinColumn(name = "owner_id", nullable = false)
    private User owner;

    @Enumerated(EnumType.STRING)
    private AssetType assetType;
    private String title;
    private String description;

    @ElementCollection 
    @Column(name = "tag")
    @CollectionTable(
        name = "asset_tags", 
        joinColumns = @JoinColumn(name = "asset_id")
    )
    private List<String> tags = new ArrayList<>();
    private String fileName;

    @Column(unique = true)
    private String fileKey;
    private String fileUrl;
    private String fileType;
    private long fileSize;

    private String thumbnailName;
    private String thumbnailKey;
    private String thumbnailUrl;
    private String thumbnailType;
    private Long thumbnailSize;

    private int favoriteCount = 0;
    private int downloadCount = 0;
    private Instant lastDownloadedAt;

    @CreatedDate
    private Instant createdAt;
    @LastModifiedDate
    private Instant updatedAt;

    public enum AssetType {
        BUNDLE,
        MODEL,
        MUSIC,
        SCENE,
        SCRIPT,
        SFX,
        TEXTURE,
    }
}
