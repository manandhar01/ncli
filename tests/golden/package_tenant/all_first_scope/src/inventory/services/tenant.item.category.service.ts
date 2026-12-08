import { Injectable, UnauthorizedException } from '@nestjs/common';
import { ItemCategoryEntity } from '../entities/item.category.entity';

@Injectable()
export class TenantItemCategoryService {
    async updateActiveStatus(
        id: number,
        tenantId: number,
        is_active: boolean,
    ): Promise<ItemCategoryEntity> {
        const record = await ItemCategoryEntity.first(id);
        if (record?.tenant_id !== tenantId) throw new UnauthorizedException();

        record.is_active = is_active;
        return record.save();
    }
}
